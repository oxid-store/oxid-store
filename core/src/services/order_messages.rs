//! Conversa entre cliente e loja dentro de um pedido.

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{
    sea_query::Expr, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, Set,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::{
    order_messages::{self as messages, Column},
    orders, store_settings, users,
};

const MAX_BODY_CHARS: usize = 2000;
/// Limite de mensagens do cliente aguardando resposta, por pedido (anti-flood).
const MAX_AWAITING_PER_ORDER: u64 = 20;

#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct NewMessageInput {
    pub body: String,
    /// Store side only: last message seen before replying. Later ones stay pending.
    /// Without it, the whole conversation counts as answered.
    pub answers_up_to: Option<Uuid>,
}

#[derive(Clone, Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct ResolveInput {
    pub answers_up_to: Option<Uuid>,
}

#[derive(Clone, Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct ListConversationsFilter {
    /// `awaiting_reply` (default), `answered` or `all`.
    pub status: Option<String>,
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Conversation {
    pub order_id: Uuid,
    pub order_number: String,
    pub order_status: String,
    pub total_cents: i64,
    pub customer_name: Option<String>,
    pub customer_email: Option<String>,
    pub awaiting_reply: bool,
    pub last_message_at: chrono::DateTime<chrono::FixedOffset>,
    /// As últimas mensagens, da mais antiga para a mais nova.
    pub messages: Vec<messages::Model>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PaginatedConversations {
    pub items: Vec<Conversation>,
    pub page: u64,
    pub per_page: u64,
    pub total: u64,
    pub awaiting_total: u64,
}

const MESSAGES_PER_CONVERSATION: usize = 20;

/// Caixa de entrada da loja. As pendentes vêm da espera mais longa para a mais curta.
pub async fn list_conversations(
    ctx: &AppContext,
    filter: ListConversationsFilter,
) -> Result<PaginatedConversations> {
    let status = filter.status.as_deref().unwrap_or("awaiting_reply");
    if !["awaiting_reply", "answered", "all"].contains(&status) {
        return Err(Error::BadRequest(format!(
            "invalid conversation status '{status}'"
        )));
    }
    let page = filter.page.unwrap_or(1).max(1);
    let per_page = filter.per_page.unwrap_or(20).clamp(1, 100);

    let mut threads: Vec<(Uuid, chrono::DateTime<chrono::FixedOffset>, bool)> =
        messages::Entity::find()
            .select_only()
            .column(Column::OrderId)
            .column_as(Column::CreatedAt.max(), "last_at")
            .column_as(Expr::cust("bool_or(needs_reply)"), "awaiting")
            .group_by(Column::OrderId)
            .into_tuple()
            .all(&ctx.db)
            .await?;

    let awaiting_total = threads.iter().filter(|t| t.2).count() as u64;
    threads.retain(|t| status == "all" || t.2 == (status == "awaiting_reply"));
    threads.sort_by_key(|t| t.1);
    if status != "awaiting_reply" {
        threads.reverse();
    }
    let total = threads.len() as u64;
    let selected: Vec<_> = threads
        .into_iter()
        .skip(((page - 1).saturating_mul(per_page)) as usize)
        .take(per_page as usize)
        .collect();

    let mut items = Vec::with_capacity(selected.len());
    for (order_id, last_message_at, awaiting_reply) in selected {
        let order = find_order(ctx, order_id).await?;
        let customer = match order.customer_id {
            Some(id) => users::find_by_id(&ctx.db, id).await?,
            None => None,
        };
        let mut thread = thread_messages(ctx, order_id).await?;
        thread.drain(..thread.len().saturating_sub(MESSAGES_PER_CONVERSATION));
        items.push(Conversation {
            order_id,
            order_number: order.order_number,
            order_status: order.status,
            total_cents: order.total_cents,
            customer_name: customer.as_ref().map(|c| c.name.clone()),
            customer_email: customer.map(|c| c.email),
            awaiting_reply,
            last_message_at,
            messages: thread,
        });
    }

    Ok(PaginatedConversations {
        items,
        page,
        per_page,
        total,
        awaiting_total,
    })
}

/// Mensagens do pedido, sem marcar nada como lido.
pub async fn thread_messages(ctx: &AppContext, order_id: Uuid) -> Result<Vec<messages::Model>> {
    find_order(ctx, order_id).await?;
    Ok(messages::Entity::find()
        .filter(Column::OrderId.eq(order_id))
        .order_by_asc(Column::CreatedAt)
        .all(&ctx.db)
        .await?)
}

/// Tira a conversa da fila (respondida, ou sem necessidade de resposta).
pub async fn resolve(ctx: &AppContext, order_id: Uuid, input: ResolveInput) -> Result<()> {
    find_order(ctx, order_id).await?;
    let mut update = messages::Entity::update_many()
        .col_expr(Column::NeedsReply, Expr::value(false))
        .filter(Column::OrderId.eq(order_id));
    if let Some(id) = input.answers_up_to {
        let seen = messages::Entity::find_by_id(id)
            .filter(Column::OrderId.eq(order_id))
            .one(&ctx.db)
            .await?
            .ok_or_else(|| Error::BadRequest("answers_up_to is not in this order".to_string()))?;
        update = update.filter(Column::CreatedAt.lte(seen.created_at));
    }
    update.exec(&ctx.db).await?;
    Ok(())
}

/// Lista a conversa e marca como lidas as mensagens do outro lado.
pub async fn read_thread(
    ctx: &AppContext,
    order_id: Uuid,
    reader_is_staff: bool,
) -> Result<Vec<messages::Model>> {
    find_order(ctx, order_id).await?;

    messages::Entity::update_many()
        .col_expr(Column::ReadAt, Expr::value(Utc::now().fixed_offset()))
        .filter(Column::OrderId.eq(order_id))
        .filter(Column::FromStaff.eq(!reader_is_staff))
        .filter(Column::ReadAt.is_null())
        .exec(&ctx.db)
        .await?;

    thread_messages(ctx, order_id).await
}

pub async fn post_message(
    ctx: &AppContext,
    order_id: Uuid,
    from_staff: bool,
    input: NewMessageInput,
) -> Result<messages::Model> {
    let body = input.body.trim();
    if body.is_empty() {
        return Err(Error::BadRequest("message body is required".to_string()));
    }
    if body.chars().count() > MAX_BODY_CHARS {
        return Err(Error::BadRequest(format!(
            "message must have at most {MAX_BODY_CHARS} characters"
        )));
    }
    find_order(ctx, order_id).await?;

    if from_staff {
        // Antes de inserir: um `answers_up_to` inválido não deve deixar a resposta gravada.
        resolve(
            ctx,
            order_id,
            ResolveInput {
                answers_up_to: input.answers_up_to,
            },
        )
        .await?;
    } else {
        if !customer_messages_enabled(ctx).await? {
            return Err(Error::BadRequest(
                "this store is not taking messages about orders right now".to_string(),
            ));
        }
        let awaiting = messages::Entity::find()
            .filter(Column::OrderId.eq(order_id))
            .filter(Column::NeedsReply.eq(true))
            .count(&ctx.db)
            .await?;
        if awaiting >= MAX_AWAITING_PER_ORDER {
            return Err(Error::BadRequest(
                "wait for the store to reply before sending more messages".to_string(),
            ));
        }
    }

    Ok(messages::ActiveModel {
        id: Set(Uuid::new_v4()),
        order_id: Set(order_id),
        from_staff: Set(from_staff),
        body: Set(body.to_string()),
        read_at: Set(None),
        needs_reply: Set(!from_staff),
        created_at: Set(Utc::now().fixed_offset()),
    }
    .insert(&ctx.db)
    .await?)
}

/// Store setting: when off, customers cannot start or continue a conversation.
/// A store that never saved its settings keeps the default (on).
pub async fn customer_messages_enabled(ctx: &AppContext) -> Result<bool> {
    Ok(store_settings::Entity::find_by_id("default".to_string())
        .one(&ctx.db)
        .await?
        .map_or(true, |s| s.customer_messages_enabled))
}

async fn find_order(ctx: &AppContext, order_id: Uuid) -> Result<orders::Model> {
    orders::Entity::find_by_id(order_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)
}
