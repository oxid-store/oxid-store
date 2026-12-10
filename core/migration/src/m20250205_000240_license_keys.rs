use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                ALTER TABLE products
                    ADD COLUMN IF NOT EXISTS license_mode text NOT NULL DEFAULT 'none';

                CREATE TABLE IF NOT EXISTS license_keys (
                    id uuid PRIMARY KEY,
                    product_id uuid NOT NULL REFERENCES products(id) ON DELETE CASCADE,
                    key text NOT NULL,
                    order_id uuid REFERENCES orders(id) ON DELETE SET NULL,
                    order_item_id uuid REFERENCES order_items(id) ON DELETE SET NULL,
                    assigned_at timestamptz,
                    revoked_at timestamptz,
                    created_at timestamptz NOT NULL,
                    UNIQUE (product_id, key)
                );
                CREATE INDEX IF NOT EXISTS idx_license_keys_order ON license_keys(order_id);
                CREATE INDEX IF NOT EXISTS idx_license_keys_product_free
                    ON license_keys(product_id)
                    WHERE order_id IS NULL AND revoked_at IS NULL;

                CREATE TABLE IF NOT EXISTS license_shortages (
                    id uuid PRIMARY KEY,
                    product_id uuid NOT NULL REFERENCES products(id) ON DELETE CASCADE,
                    order_id uuid NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
                    order_item_id uuid NOT NULL REFERENCES order_items(id) ON DELETE CASCADE,
                    missing_count integer NOT NULL,
                    created_at timestamptz NOT NULL,
                    resolved_at timestamptz,
                    UNIQUE (order_item_id)
                );
                CREATE INDEX IF NOT EXISTS idx_license_shortages_open
                    ON license_shortages(product_id)
                    WHERE resolved_at IS NULL;
                "#,
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                DROP TABLE IF EXISTS license_shortages;
                DROP TABLE IF EXISTS license_keys;
                ALTER TABLE products DROP COLUMN IF EXISTS license_mode;
                "#,
            )
            .await?;
        Ok(())
    }
}
