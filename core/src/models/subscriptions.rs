use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "subscriptions")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub plan_id: Uuid,
    pub customer_id: Uuid,
    /// `pending` (first payment not made), `active`, `past_due`, `paused` or `canceled`.
    pub status: String,
    pub price_cents: i64,
    pub billing_interval: String,
    pub payment_plugin_id: Option<String>,
    /// End of the paid period, and so the next renewal date.
    pub current_period_end: DateTimeWithTimeZone,
    pub cancel_at_period_end: bool,
    pub canceled_at: Option<DateTimeWithTimeZone>,
    pub paused_at: Option<DateTimeWithTimeZone>,
    /// The gateway token of the card renewals are charged to, encrypted. Gone once canceled.
    pub saved_card_encrypted: Option<String>,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
