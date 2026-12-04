use axum::extract::Path;
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::services::{
    after_sales::{self, ReturnInput},
    audit::AuditActor,
    auth::AuthUser,
};

pub(crate) async fn overview(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    after_sales::owned_order(&ctx, auth.user.id, id).await?;
    format::json(after_sales::overview(&ctx, id).await?.for_customer())
}

pub(crate) async fn request_return(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<ReturnInput>,
) -> Result<Response> {
    let actor = AuditActor::customer(&auth.user, None);
    format::json(after_sales::request_return(&ctx, id, Some(auth.user.id), input, &actor).await?)
}

pub(crate) async fn cancel_return(
    auth: AuthUser,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    let actor = AuditActor::customer(&auth.user, None);
    format::json(after_sales::cancel_own_return(&ctx, auth.user.id, id, &actor).await?)
}
