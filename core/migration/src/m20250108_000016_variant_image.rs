use sea_orm_migration::prelude::*;

use crate::m20250101_000003_product_variants::ProductVariants;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(ProductVariants::Table)
                    .add_column_if_not_exists(
                        ColumnDef::new(VariantImageCol::ImageUrl)
                            .string_len(1024)
                            .null(),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(ProductVariants::Table)
                    .drop_column(VariantImageCol::ImageUrl)
                    .to_owned(),
            )
            .await
    }
}

#[derive(DeriveIden)]
enum VariantImageCol {
    ImageUrl,
}
