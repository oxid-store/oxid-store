use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            "ALTER TABLE store_settings
                 ADD COLUMN IF NOT EXISTS installment_rules jsonb NOT NULL DEFAULT '[]',
                 ADD COLUMN IF NOT EXISTS min_installment_cents integer NOT NULL DEFAULT 500,
                 ADD COLUMN IF NOT EXISTS min_installments_order_cents integer NOT NULL DEFAULT 0",
        )
        .await?;
        db.execute_unprepared(
            "ALTER TABLE orders
                 ADD COLUMN IF NOT EXISTS installments integer NOT NULL DEFAULT 1,
                 ADD COLUMN IF NOT EXISTS installment_fee_cents bigint NOT NULL DEFAULT 0",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            "ALTER TABLE orders
                 DROP COLUMN IF EXISTS installments,
                 DROP COLUMN IF EXISTS installment_fee_cents",
        )
        .await?;
        db.execute_unprepared(
            "ALTER TABLE store_settings
                 DROP COLUMN IF EXISTS installment_rules,
                 DROP COLUMN IF EXISTS min_installment_cents,
                 DROP COLUMN IF EXISTS min_installments_order_cents",
        )
        .await?;
        Ok(())
    }
}
