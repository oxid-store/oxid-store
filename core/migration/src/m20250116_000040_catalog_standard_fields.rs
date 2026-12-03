use std::collections::HashSet;

use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::{ConnectionTrait, DbBackend, Statement};

use crate::m20250101_000001_users::Users;
use crate::m20250101_000002_products::Products;
use crate::m20250101_000003_product_variants::ProductVariants;
use crate::m20250103_000007_orders::Orders;
use crate::m20250103_000008_order_items::OrderItems;

#[derive(DeriveMigrationName)]
pub struct Migration;

fn slugify(input: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;

    for ch in input.trim().chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            slug.push(lower);
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }

    slug.trim_matches('-').to_string()
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        // 1. Tabela de fabricantes (manufacturers)
        manager
            .create_table(
                Table::create()
                    .table(Manufacturers::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Manufacturers::Id)
                            .uuid()
                            .not_null()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(Manufacturers::Name)
                            .string_len(150)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Manufacturers::Slug)
                            .string_len(150)
                            .not_null()
                            .unique_key(),
                    )
                    .col(ColumnDef::new(Manufacturers::LogoUrl).string_len(500).null())
                    .col(ColumnDef::new(Manufacturers::Website).string_len(500).null())
                    .col(
                        ColumnDef::new(Manufacturers::ExternalId)
                            .string_len(120)
                            .null(),
                    )
                    .col(
                        ColumnDef::new(Manufacturers::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .col(
                        ColumnDef::new(Manufacturers::UpdatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await?;

        // Índice único case-insensitive no nome e índice parcial no external_id
        db.execute_unprepared(
            "CREATE UNIQUE INDEX IF NOT EXISTS uq_manufacturers_name_lower \
             ON manufacturers (LOWER(BTRIM(name)))",
        )
        .await?;
        db.execute_unprepared(
            "CREATE UNIQUE INDEX IF NOT EXISTS uq_manufacturers_external_id \
             ON manufacturers (external_id) WHERE external_id IS NOT NULL",
        )
        .await?;

        // 2. Campos padrão em products (manufacturer_id, ncm, origin_code, external_id)
        manager
            .alter_table(
                Table::alter()
                    .table(Products::Table)
                    .add_column_if_not_exists(
                        ColumnDef::new(ProductsExtra::ManufacturerId).uuid().null(),
                    )
                    .add_column_if_not_exists(
                        ColumnDef::new(ProductsExtra::Ncm).string_len(8).null(),
                    )
                    .add_column_if_not_exists(
                        ColumnDef::new(ProductsExtra::OriginCode)
                            .string_len(16)
                            .null(),
                    )
                    .add_column_if_not_exists(
                        ColumnDef::new(ProductsExtra::ExternalId)
                            .string_len(120)
                            .null(),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk_products_manufacturer_id")
                    .from(Products::Table, ProductsExtra::ManufacturerId)
                    .to(Manufacturers::Table, Manufacturers::Id)
                    .on_delete(ForeignKeyAction::Restrict)
                    .on_update(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_products_manufacturer_id")
                    .table(Products::Table)
                    .col(ProductsExtra::ManufacturerId)
                    .to_owned(),
            )
            .await?;

        db.execute_unprepared(
            "CREATE UNIQUE INDEX IF NOT EXISTS uq_products_external_id \
             ON products (external_id) WHERE external_id IS NOT NULL",
        )
        .await?;

        // 3. Migra valores distintos de products.brand para manufacturers e vincula products.manufacturer_id
        let existing_slug_rows = db
            .query_all_raw(Statement::from_string(
                DbBackend::Postgres,
                "SELECT slug FROM manufacturers".to_string(),
            ))
            .await?;
        let mut used_slugs: HashSet<String> = existing_slug_rows
            .into_iter()
            .filter_map(|row| row.try_get::<String>("", "slug").ok())
            .collect();

        let brand_rows = db
            .query_all_raw(Statement::from_string(
                DbBackend::Postgres,
                "SELECT DISTINCT ON (LOWER(BTRIM(brand))) BTRIM(brand) AS name \
                 FROM products \
                 WHERE brand IS NOT NULL AND BTRIM(brand) <> '' \
                 ORDER BY LOWER(BTRIM(brand)), created_at ASC"
                    .to_string(),
            ))
            .await?;

        for row in brand_rows {
            let name: String = row.try_get("", "name")?;
            let existing = db
                .query_one_raw(Statement::from_sql_and_values(
                    DbBackend::Postgres,
                    "SELECT id::text AS id, name FROM manufacturers WHERE LOWER(BTRIM(name)) = LOWER($1)",
                    [name.clone().into()],
                ))
                .await?;

            let (manufacturer_id, canonical_name): (String, String) = if let Some(m) = existing {
                (m.try_get("", "id")?, m.try_get("", "name")?)
            } else {
                let mut base = slugify(&name);
                if base.is_empty() {
                    base = "manufacturer".to_string();
                }
                let mut candidate = base.clone();
                let mut suffix = 2u32;
                while used_slugs.contains(&candidate) {
                    candidate = format!("{base}-{suffix}");
                    suffix += 1;
                }
                used_slugs.insert(candidate.clone());

                let inserted = db
                    .query_one_raw(Statement::from_sql_and_values(
                        DbBackend::Postgres,
                        "INSERT INTO manufacturers (id, name, slug) \
                         VALUES (gen_random_uuid(), $1, $2) \
                         RETURNING id::text AS id, name",
                        [name.clone().into(), candidate.into()],
                    ))
                    .await?
                    .ok_or_else(|| {
                        DbErr::Custom("failed to insert migrated manufacturer".to_string())
                    })?;

                (inserted.try_get("", "id")?, inserted.try_get("", "name")?)
            };

            db.execute_raw(Statement::from_sql_and_values(
                DbBackend::Postgres,
                "UPDATE products \
                 SET manufacturer_id = $1::uuid, brand = $2 \
                 WHERE manufacturer_id IS NULL \
                   AND brand IS NOT NULL \
                   AND LOWER(BTRIM(brand)) = LOWER($3)",
                [manufacturer_id.into(), canonical_name.into(), name.into()],
            ))
            .await?;
        }

        // 4. Campos padrão em product_variants (cost_cents, gtin, external_id)
        manager
            .alter_table(
                Table::alter()
                    .table(ProductVariants::Table)
                    .add_column_if_not_exists(
                        ColumnDef::new(VariantsExtra::CostCents)
                            .big_integer()
                            .null(),
                    )
                    .add_column_if_not_exists(
                        ColumnDef::new(VariantsExtra::Gtin).string_len(14).null(),
                    )
                    .add_column_if_not_exists(
                        ColumnDef::new(VariantsExtra::ExternalId)
                            .string_len(120)
                            .null(),
                    )
                    .to_owned(),
            )
            .await?;

        db.execute_unprepared(
            "CREATE UNIQUE INDEX IF NOT EXISTS uq_product_variants_external_id \
             ON product_variants (external_id) WHERE external_id IS NOT NULL",
        )
        .await?;

        // 5. Campos de cliente em users (document, phone, external_id)
        manager
            .alter_table(
                Table::alter()
                    .table(Users::Table)
                    .add_column_if_not_exists(
                        ColumnDef::new(UsersExtra::Document).string_len(64).null(),
                    )
                    .add_column_if_not_exists(
                        ColumnDef::new(UsersExtra::Phone).string_len(32).null(),
                    )
                    .add_column_if_not_exists(
                        ColumnDef::new(UsersExtra::ExternalId)
                            .string_len(120)
                            .null(),
                    )
                    .to_owned(),
            )
            .await?;

        db.execute_unprepared(
            "CREATE UNIQUE INDEX IF NOT EXISTS uq_users_external_id \
             ON users (external_id) WHERE external_id IS NOT NULL",
        )
        .await?;

        // 6. external_id em orders
        manager
            .alter_table(
                Table::alter()
                    .table(Orders::Table)
                    .add_column_if_not_exists(
                        ColumnDef::new(OrdersExtra::ExternalId)
                            .string_len(120)
                            .null(),
                    )
                    .to_owned(),
            )
            .await?;

        db.execute_unprepared(
            "CREATE UNIQUE INDEX IF NOT EXISTS uq_orders_external_id \
             ON orders (external_id) WHERE external_id IS NOT NULL",
        )
        .await?;

        // 7. Snapshot histórico de custo em order_items (unit_cost_cents)
        manager
            .alter_table(
                Table::alter()
                    .table(OrderItems::Table)
                    .add_column_if_not_exists(
                        ColumnDef::new(OrderItemsExtra::UnitCostCents)
                            .big_integer()
                            .null(),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();

        manager
            .alter_table(
                Table::alter()
                    .table(OrderItems::Table)
                    .drop_column(OrderItemsExtra::UnitCostCents)
                    .to_owned(),
            )
            .await?;

        db.execute_unprepared("DROP INDEX IF EXISTS uq_orders_external_id")
            .await?;
        manager
            .alter_table(
                Table::alter()
                    .table(Orders::Table)
                    .drop_column(OrdersExtra::ExternalId)
                    .to_owned(),
            )
            .await?;

        db.execute_unprepared("DROP INDEX IF EXISTS uq_users_external_id")
            .await?;
        manager
            .alter_table(
                Table::alter()
                    .table(Users::Table)
                    .drop_column(UsersExtra::ExternalId)
                    .drop_column(UsersExtra::Phone)
                    .drop_column(UsersExtra::Document)
                    .to_owned(),
            )
            .await?;

        db.execute_unprepared("DROP INDEX IF EXISTS uq_product_variants_external_id")
            .await?;
        manager
            .alter_table(
                Table::alter()
                    .table(ProductVariants::Table)
                    .drop_column(VariantsExtra::ExternalId)
                    .drop_column(VariantsExtra::Gtin)
                    .drop_column(VariantsExtra::CostCents)
                    .to_owned(),
            )
            .await?;

        db.execute_unprepared("DROP INDEX IF EXISTS uq_products_external_id")
            .await?;
        db.execute_unprepared("DROP INDEX IF EXISTS idx_products_manufacturer_id")
            .await?;
        manager
            .drop_foreign_key(
                ForeignKey::drop()
                    .name("fk_products_manufacturer_id")
                    .table(Products::Table)
                    .to_owned(),
            )
            .await?;
        manager
            .alter_table(
                Table::alter()
                    .table(Products::Table)
                    .drop_column(ProductsExtra::ExternalId)
                    .drop_column(ProductsExtra::OriginCode)
                    .drop_column(ProductsExtra::Ncm)
                    .drop_column(ProductsExtra::ManufacturerId)
                    .to_owned(),
            )
            .await?;

        manager
            .drop_table(Table::drop().table(Manufacturers::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
pub enum Manufacturers {
    Table,
    Id,
    Name,
    Slug,
    LogoUrl,
    Website,
    ExternalId,
    CreatedAt,
    UpdatedAt,
}

#[derive(DeriveIden)]
enum ProductsExtra {
    ManufacturerId,
    Ncm,
    OriginCode,
    ExternalId,
}

#[derive(DeriveIden)]
enum VariantsExtra {
    CostCents,
    Gtin,
    ExternalId,
}

#[derive(DeriveIden)]
enum UsersExtra {
    Document,
    Phone,
    ExternalId,
}

#[derive(DeriveIden)]
enum OrdersExtra {
    ExternalId,
}

#[derive(DeriveIden)]
enum OrderItemsExtra {
    UnitCostCents,
}
