use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(OrderMessages::Table)
                    .add_column_if_not_exists(
                        ColumnDef::new(OrderMessages::NeedsReply)
                            .boolean()
                            .not_null()
                            .default(false),
                    )
                    .to_owned(),
            )
            .await?;

        // Mensagens de clientes sem resposta posterior da loja continuam pendentes.
        manager
            .get_connection()
            .execute_unprepared(
                "UPDATE order_messages m SET needs_reply = TRUE \
                 WHERE NOT m.from_staff AND NOT EXISTS ( \
                     SELECT 1 FROM order_messages s \
                     WHERE s.order_id = m.order_id AND s.from_staff AND s.created_at >= m.created_at)",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(OrderMessages::Table)
                    .drop_column(OrderMessages::NeedsReply)
                    .to_owned(),
            )
            .await
    }
}

#[derive(DeriveIden)]
enum OrderMessages {
    Table,
    NeedsReply,
}
