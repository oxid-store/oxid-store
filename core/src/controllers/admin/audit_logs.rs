use axum::extract::{Path, Query};
use loco_rs::prelude::*;
use uuid::Uuid;

use crate::services::{
    audit::{self, ListAuditLogsFilter, StockHistoryFilter},
    auth::AuthAdminOnly,
};

pub(crate) async fn list(
    _admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Query(filter): Query<ListAuditLogsFilter>,
) -> Result<Response> {
    format::json(audit::list_audit_logs(&ctx, filter).await?)
}

pub(crate) async fn variant_stock_history(
    _admin: AuthAdminOnly,
    State(ctx): State<AppContext>,
    Path(variant_id): Path<Uuid>,
    Query(filter): Query<StockHistoryFilter>,
) -> Result<Response> {
    format::json(audit::list_variant_stock_history(&ctx, variant_id, filter).await?)
}
