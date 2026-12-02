use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(StoreSettings::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(StoreSettings::Id)
                            .string_len(32)
                            .not_null()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(StoreSettings::StoreName)
                            .string_len(160)
                            .not_null()
                            .default("OxidStore"),
                    )
                    .col(ColumnDef::new(StoreSettings::StoreDescription).text().null())
                    .col(
                        ColumnDef::new(StoreSettings::SupportEmail)
                            .string_len(255)
                            .null(),
                    )
                    .col(
                        ColumnDef::new(StoreSettings::DefaultLocale)
                            .string_len(16)
                            .not_null()
                            .default("pt-BR"),
                    )
                    .col(
                        ColumnDef::new(StoreSettings::DefaultCurrency)
                            .string_len(8)
                            .not_null()
                            .default("BRL"),
                    )
                    .col(
                        ColumnDef::new(StoreSettings::AcceptedCurrencies)
                            .json_binary()
                            .not_null()
                            .default("[\"BRL\"]"),
                    )
                    .col(
                        ColumnDef::new(StoreSettings::CountryCode)
                            .string_len(8)
                            .not_null()
                            .default("BR"),
                    )
                    .col(
                        ColumnDef::new(StoreSettings::Timezone)
                            .string_len(64)
                            .not_null()
                            .default("America/Sao_Paulo"),
                    )
                    .col(
                        ColumnDef::new(StoreSettings::WeightUnit)
                            .string_len(8)
                            .not_null()
                            .default("g"),
                    )
                    .col(
                        ColumnDef::new(StoreSettings::DimensionUnit)
                            .string_len(8)
                            .not_null()
                            .default("cm"),
                    )
                    .col(
                        ColumnDef::new(StoreSettings::UpdatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(StoreSettings::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum StoreSettings {
    Table,
    Id,
    StoreName,
    StoreDescription,
    SupportEmail,
    DefaultLocale,
    DefaultCurrency,
    AcceptedCurrencies,
    CountryCode,
    Timezone,
    WeightUnit,
    DimensionUnit,
    UpdatedAt,
}
