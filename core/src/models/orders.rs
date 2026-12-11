use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "orders")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    #[sea_orm(unique)]
    pub order_number: String,
    pub customer_id: Option<Uuid>,
    pub customer_email: Option<String>,
    pub status: String,
    pub subtotal_cents: i64,
    pub shipping_cents: i64,
    pub discount_cents: i64,
    pub discount_code: Option<String>,
    /// Includes `installment_fee_cents`: what the customer is charged.
    pub total_cents: i64,
    /// Card installments chosen at payment time (1 = in full).
    pub installments: i32,
    /// Interest charged to the customer for the installments, already part of `total_cents`.
    pub installment_fee_cents: i64,
    #[sea_orm(column_type = "JsonBinary")]
    pub shipping_address: Json,
    pub payment_plugin_id: Option<String>,
    /// Who pays, for gateways that ask for it. Cleared when the customer's data is erased.
    pub customer_name: Option<String>,
    pub customer_document: Option<String>,
    /// What the customer chose to pay with (`pix`, `boleto`, `credit_card`), for plugins that offer several.
    pub payment_method: Option<String>,
    pub payment_external_id: Option<String>,
    pub external_id: Option<String>,
    #[sea_orm(column_type = "JsonBinary")]
    pub payment_payload: Json,
    pub reservation_expires_at: Option<DateTimeWithTimeZone>,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::order_items::Entity")]
    Items,
}

impl Related<super::order_items::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Items.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
