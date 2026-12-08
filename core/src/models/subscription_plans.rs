use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// What a customer can subscribe to. The price lives here and is copied to each subscription,
/// so changing it only affects new subscribers.
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "subscription_plans")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub name: String,
    pub variant_id: Uuid,
    pub price_cents: i64,
    pub billing_interval: String,
    pub is_active: bool,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
