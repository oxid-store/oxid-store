use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(PluginVersions::Table)
                    .if_not_exists()
                    .col(ColumnDef::new(PluginVersions::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(PluginVersions::PluginId).uuid().not_null())
                    .col(ColumnDef::new(PluginVersions::Version).string_len(64).not_null())
                    .col(ColumnDef::new(PluginVersions::Sha256).string_len(64).not_null())
                    .col(ColumnDef::new(PluginVersions::Manifest).json_binary().not_null())
                    .col(ColumnDef::new(PluginVersions::ConfigEncrypted).text().not_null())
                    .col(
                        ColumnDef::new(PluginVersions::InstalledAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_plugin_versions_plugin")
                            .from(PluginVersions::Table, PluginVersions::PluginId)
                            .to(Plugins::Table, Plugins::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_plugin_versions_plugin_version")
                    .table(PluginVersions::Table)
                    .col(PluginVersions::PluginId)
                    .col(PluginVersions::Version)
                    .unique()
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(PluginVersions::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum PluginVersions {
    Table,
    Id,
    PluginId,
    Version,
    Sha256,
    Manifest,
    ConfigEncrypted,
    InstalledAt,
}

#[derive(DeriveIden)]
enum Plugins {
    Table,
    Id,
}
