use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// The right of one order to download one file. Rows are created the first time the order's
/// downloads are listed; whether the order still deserves access is checked on every download.
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "download_grants")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub order_id: Uuid,
    pub file_id: Uuid,
    pub download_count: i32,
    pub max_downloads: i32,
    pub last_download_at: Option<DateTimeWithTimeZone>,
    pub revoked_at: Option<DateTimeWithTimeZone>,
    pub created_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
