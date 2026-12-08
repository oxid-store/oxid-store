use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// The owner's own subject and text for one message; messages without a row use the built-in wording.
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "email_templates")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub key: String,
    /// `None` while the owner has not replaced the built-in wording (the row may only hold the switch).
    pub subject: Option<String>,
    pub body: Option<String>,
    pub enabled: bool,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
