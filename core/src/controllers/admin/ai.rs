use loco_rs::prelude::*;

use crate::services::{
    ai_chat::{self, ChatRequest},
    auth::AuthAdminOnly,
    rate_limit,
};

pub(crate) async fn status(
    _admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    format::json(ai_chat::status(&ctx).await?)
}

/// Only the store owner: the chat reaches every tool of the store.
pub(crate) async fn chat(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Json(input): Json<ChatRequest>,
) -> Result<Response> {
    let key = admin.user.id.to_string();
    if rate_limit::is_blocked(rate_limit::AI_CHAT, &key) {
        return Err(rate_limit::too_many_requests());
    }
    rate_limit::record(rate_limit::AI_CHAT, &key);
    let mut actor = admin.audit_actor();
    actor.actor_type = "ai_chat".to_string();
    actor.actor_label = format!("AI chat · {}", actor.actor_label);
    format::json(ai_chat::chat(&ctx, input, &actor).await?)
}
