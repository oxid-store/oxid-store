use sea_orm_migration::prelude::*;

use crate::m20250101_000002_products::Products;
use crate::m20250101_000003_product_variants::ProductVariants;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Enriquecimento de produtos (marca + SEO, inspirado no Lunar)
        manager
            .alter_table(
                Table::alter()
                    .table(Products::Table)
                    .add_column_if_not_exists(ColumnDef::new(ProductsExtra::Brand).string_len(120).null())
                    .add_column_if_not_exists(ColumnDef::new(ProductsExtra::SeoTitle).string_len(255).null())
                    .add_column_if_not_exists(ColumnDef::new(ProductsExtra::SeoDescription).text().null())
                    .to_owned(),
            )
            .await?;

        // Enriquecimento de SKUs (preço "de/por" + peso e dimensões para frete)
        manager
            .alter_table(
                Table::alter()
                    .table(ProductVariants::Table)
                    .add_column_if_not_exists(
                        ColumnDef::new(VariantsExtra::CompareAtPriceCents)
                            .big_integer()
                            .null(),
                    )
                    .add_column_if_not_exists(
                        ColumnDef::new(VariantsExtra::WeightGrams)
                            .integer()
                            .not_null()
                            .default(0),
                    )
                    .add_column_if_not_exists(
                        ColumnDef::new(VariantsExtra::LengthCm)
                            .integer()
                            .not_null()
                            .default(0),
                    )
                    .add_column_if_not_exists(
                        ColumnDef::new(VariantsExtra::WidthCm)
                            .integer()
                            .not_null()
                            .default(0),
                    )
                    .add_column_if_not_exists(
                        ColumnDef::new(VariantsExtra::HeightCm)
                            .integer()
                            .not_null()
                            .default(0),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                Table::alter()
                    .table(Products::Table)
                    .drop_column(ProductsExtra::Brand)
                    .drop_column(ProductsExtra::SeoTitle)
                    .drop_column(ProductsExtra::SeoDescription)
                    .to_owned(),
            )
            .await?;

        manager
            .alter_table(
                Table::alter()
                    .table(ProductVariants::Table)
                    .drop_column(VariantsExtra::CompareAtPriceCents)
                    .drop_column(VariantsExtra::WeightGrams)
                    .drop_column(VariantsExtra::LengthCm)
                    .drop_column(VariantsExtra::WidthCm)
                    .drop_column(VariantsExtra::HeightCm)
                    .to_owned(),
            )
            .await
    }
}

#[derive(DeriveIden)]
enum ProductsExtra {
    Brand,
    SeoTitle,
    SeoDescription,
}

#[derive(DeriveIden)]
enum VariantsExtra {
    CompareAtPriceCents,
    WeightGrams,
    LengthCm,
    WidthCm,
    HeightCm,
}
