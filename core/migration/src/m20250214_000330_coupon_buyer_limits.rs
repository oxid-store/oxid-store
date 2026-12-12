use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Old coupons keep working exactly as before: not first-purchase only, no per-customer limit.
        // `max_uses_per_customer` null means no limit.
        manager
            .get_connection()
            .execute_unprepared(
                "ALTER TABLE discounts ADD COLUMN IF NOT EXISTS first_order_only boolean NOT NULL DEFAULT false; \
                 ALTER TABLE discounts ADD COLUMN IF NOT EXISTS max_uses_per_customer integer NULL; \
                 CREATE INDEX IF NOT EXISTS idx_orders_discount_code ON orders (discount_code) WHERE discount_code IS NOT NULL; \
                 CREATE INDEX IF NOT EXISTS idx_orders_customer_email_lower ON orders (lower(btrim(customer_email))) WHERE customer_email IS NOT NULL;",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "DROP INDEX IF EXISTS idx_orders_customer_email_lower; \
                 DROP INDEX IF EXISTS idx_orders_discount_code; \
                 ALTER TABLE discounts DROP COLUMN IF EXISTS max_uses_per_customer; \
                 ALTER TABLE discounts DROP COLUMN IF EXISTS first_order_only;",
            )
            .await?;
        Ok(())
    }
}
