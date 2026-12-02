use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Plugins::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(Plugins::Id).uuid().not_null().primary_key())
                    .col(
                        ColumnDef::new(Plugins::Slug)
                            .string_len(100)
                            .not_null()
                            .unique_key(),
                    )
                    .col(ColumnDef::new(Plugins::Name).string_len(150).not_null())
                    .col(ColumnDef::new(Plugins::Version).string_len(50).not_null())
                    .col(
                        ColumnDef::new(Plugins::PluginType)
                            .string_len(32)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Plugins::IsActive)
                            .boolean()
                            .not_null()
                            .default(false),
                    )
                    .col(
                        ColumnDef::new(Plugins::Manifest)
                            .json_binary()
                            .not_null()
                            .default("{}"),
                    )
                    .col(
                        ColumnDef::new(Plugins::ConfigEncrypted)
                            .text()
                            .not_null()
                            .default(""),
                    )
                    .col(
                        ColumnDef::new(Plugins::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(Plugins::UpdatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_plugins_type_active")
                    .table(Plugins::Table)
                    .col(Plugins::PluginType)
                    .col(Plugins::IsActive)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Plugins::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
pub enum Plugins {
    Table,
    Id,
    Slug,
    Name,
    Version,
    PluginType,
    IsActive,
    Manifest,
    ConfigEncrypted,
    CreatedAt,
    UpdatedAt,
}
