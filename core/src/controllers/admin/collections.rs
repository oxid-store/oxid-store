use axum::extract::Path;
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::services::{
    auth::AuthAdmin,
    collections::{self, CreateCollectionInput, UpdateCollectionInput},
};

pub(crate) async fn list(_admin: AuthAdmin, State(ctx): State<AppContext>) -> Result<Response> {
    let items = collections::list_collections(&ctx).await?;
    format::json(items)
}

pub(crate) async fn create(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Json(input): Json<CreateCollectionInput>,
) -> Result<Response> {
    let item = collections::create_collection(&ctx, input, &admin.audit_actor()).await?;
    format::json(item)
}

pub(crate) async fn update(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateCollectionInput>,
) -> Result<Response> {
    let item = collections::update_collection(&ctx, id, input, &admin.audit_actor()).await?;
    format::json(item)
}

pub(crate) async fn remove(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    collections::delete_collection(&ctx, id, &admin.audit_actor()).await?;
    format::empty()
}
