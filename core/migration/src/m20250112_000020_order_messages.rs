use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(OrderMessages::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(OrderMessages::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(OrderMessages::OrderId).uuid().not_null())
                    .col(ColumnDef::new(OrderMessages::FromStaff).boolean().not_null())
                    .col(ColumnDef::new(OrderMessages::Body).text().not_null())
                    .col(ColumnDef::new(OrderMessages::ReadAt).timestamp_with_time_zone())
                    .col(
                        ColumnDef::new(OrderMessages::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_order_messages_order")
                            .from(OrderMessages::Table, OrderMessages::OrderId)
                            .to(Orders::Table, Orders::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_order_messages_order")
                    .table(OrderMessages::Table)
                    .col(OrderMessages::OrderId)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(OrderMessages::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum OrderMessages {
    Table,
    Id,
    OrderId,
    FromStaff,
    Body,
    ReadAt,
    CreatedAt,
}

#[derive(DeriveIden)]
enum Orders {
    Table,
    Id,
}
