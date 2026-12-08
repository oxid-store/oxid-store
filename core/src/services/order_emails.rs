//! Queues the e-mails customers get about their orders, from the domain events.

use async_trait::async_trait;
use loco_rs::prelude::*;
use sea_orm::{ColumnTrait, DatabaseTransaction, EntityTrait, QueryFilter, QueryOrder};

use crate::{
    models::{domain_events, orders, shipments, users},
    services::{
        email_texts::{self, Language},
        downloads,
        events::{self, EventSubscriber},
        mail, store_settings,
    },
};

pub struct OrderEmailSubscriber {
    pub ctx: AppContext,
}

/// The order status a message talks about. Payment and cancellation have their own events, so a
/// status change only matters for shipping.
fn subject_status(event: &domain_events::Model) -> Option<&str> {
    match event.event_type.as_str() {
        events::ORDER_CREATED => Some("pending_payment"),
        events::ORDER_PAID => Some("paid"),
        events::ORDER_CANCELED => Some("canceled"),
        events::ORDER_STATUS_CHANGED => event
            .payload
            .get("status")
            .and_then(|v| v.as_str())
            .filter(|s| matches!(*s, "shipped" | "delivered")),
        _ => None,
    }
}

#[async_trait]
impl EventSubscriber for OrderEmailSubscriber {
    fn kind(&self) -> &'static str {
        "order_emails"
    }

    async fn on_event(
        &self,
        txn: &DatabaseTransaction,
        event: &domain_events::Model,
    ) -> Result<u64> {
        let Some(status) = subject_status(event) else {
            return Ok(0);
        };
        if !mail::is_configured(&self.ctx).await? {
            return Ok(0);
        }
        if mail::load_settings(txn)
            .await?
            .is_some_and(|s| !s.order_emails)
        {
            return Ok(0);
        }
        let Some(order) = orders::Entity::find_by_id(event.entity_id).one(txn).await? else {
            return Ok(0);
        };
        let account = match order.customer_id {
            Some(id) => users::Entity::find_by_id(id).one(txn).await?,
            None => None,
        };
        let Some(to) = account
            .map(|user| user.email)
            .or_else(|| order.customer_email.clone())
            .filter(|email| email.contains('@'))
        else {
            return Ok(0);
        };

        let store = store_settings::get_settings(&self.ctx).await?;
        let language = Language::from_locale(&store.default_locale);
        let total =
            email_texts::format_amount(language, &store.default_currency, order.total_cents);
        let Some(mut email) = email_texts::order_update(
            language,
            &store.store_name,
            &to,
            &order.order_number,
            status,
            &total,
        ) else {
            return Ok(0);
        };
        if status == "shipped" {
            let sent = shipments::Entity::find()
                .filter(shipments::Column::OrderId.eq(order.id))
                .order_by_desc(shipments::Column::CreatedAt)
                .one(txn)
                .await?;
            if let Some(sent) = sent {
                let tracking: Vec<String> = [
                    Some(sent.carrier),
                    sent.tracking_code,
                    sent.tracking_url,
                ]
                .into_iter()
                .flatten()
                .collect();
                email.body.push_str(&format!("\n\n{}\n", tracking.join("\n")));
            }
        }
        if status == "paid" {
            // Digital products: the links to download them. They are signed and expire, so
            // the e-mail needs the store's public address (`PUBLIC_URL`) to build them.
            if let Ok(list) = downloads::list_for_order(&self.ctx, order.id).await {
                let base = std::env::var("PUBLIC_URL")
                    .ok()
                    .map(|u| u.trim().trim_end_matches('/').to_string())
                    .filter(|u| u.starts_with("http"));
                let links: Vec<String> = list
                    .iter()
                    .filter_map(|d| {
                        let url = d.url.as_ref()?;
                        Some(format!("{}: {}{}", d.file_name, base.as_deref()?, url))
                    })
                    .collect();
                if !links.is_empty() {
                    email.body.push_str(&format!(
                        "\n\n{}\n{}\n",
                        language.pick(
                            "Seus downloads (os links expiram em 7 dias; peça outros na página do pedido):",
                            "Sus descargas (los enlaces caducan en 7 días; pida otros en la página del pedido):",
                            "Your downloads (links expire in 7 days; get new ones on your order page):",
                        ),
                        links.join("\n")
                    ));
                } else if !list.is_empty() {
                    email.body.push_str(&format!(
                        "\n\n{}\n",
                        language.pick(
                            "Seus downloads estão disponíveis na página do pedido.",
                            "Sus descargas están disponibles en la página del pedido.",
                            "Your downloads are available on your order page.",
                        )
                    ));
                }
            }
        }
        mail::enqueue(txn, email).await?;
        Ok(1)
    }
}
