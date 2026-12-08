use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// Links a subscription to the order of each billing cycle, so reports, refunds and after-sales
/// keep working on ordinary orders.
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "subscription_orders")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub order_id: Uuid,
    pub subscription_id: Uuid,
    pub cycle: i32,
    pub created_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
