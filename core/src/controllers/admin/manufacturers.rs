use axum::extract::{Path, Query};
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::services::{
    auth::AuthAdmin,
    manufacturers::{
        self, CreateManufacturerInput, ListManufacturersFilter, UpdateManufacturerInput,
    },
};

async fn list(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Query(filter): Query<ListManufacturersFilter>,
) -> Result<Response> {
    let items = manufacturers::list_manufacturers(&ctx, filter).await?;
    format::json(items)
}

async fn get_one(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    let item = manufacturers::get_manufacturer_by_id(&ctx, id).await?;
    format::json(item)
}

async fn create(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Json(input): Json<CreateManufacturerInput>,
) -> Result<Response> {
    let item = manufacturers::create_manufacturer(&ctx, input, &admin.audit_actor()).await?;
    format::json(item)
}

async fn update(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateManufacturerInput>,
) -> Result<Response> {
    let item = manufacturers::update_manufacturer(&ctx, id, input, &admin.audit_actor()).await?;
    format::json(item)
}

async fn remove(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    manufacturers::delete_manufacturer(&ctx, id, &admin.audit_actor()).await?;
    format::empty()
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/v1/admin/manufacturers")
        .add("/", get(list))
        .add("/", post(create))
        .add("/{id}", get(get_one))
        .add("/{id}", put(update))
        .add("/{id}", delete(remove))
}
