use axum::extract::Path;
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::services::{
    auth::{AuthAdmin, AuthAdminOnly},
    team::{self, NewMemberInput, OwnPasswordInput, UpdateMemberInput},
};

pub(crate) async fn list(_admin: AuthAdminOnly, State(ctx): State<AppContext>) -> Result<Response> {
    format::json(team::list(&ctx).await?)
}

pub(crate) async fn create(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Json(input): Json<NewMemberInput>,
) -> Result<Response> {
    format::json(team::add(&ctx, input, &admin.audit_actor()).await?)
}

pub(crate) async fn update(
    admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateMemberInput>,
) -> Result<Response> {
    let actor = admin.audit_actor();
    format::json(team::update(&ctx, &admin.user, id, input, &actor).await?)
}

pub(crate) async fn own_password(
    admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Json(input): Json<OwnPasswordInput>,
) -> Result<Response> {
    let actor = admin.audit_actor();
    format::json(team::change_own_password(&ctx, admin.user, input, &actor).await?)
}
