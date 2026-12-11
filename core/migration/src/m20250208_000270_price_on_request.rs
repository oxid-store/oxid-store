use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            "ALTER TABLE products ADD COLUMN IF NOT EXISTS price_on_request boolean NOT NULL DEFAULT false",
        )
        .await?;
        db.execute_unprepared(
            "ALTER TABLE store_settings ADD COLUMN IF NOT EXISTS whatsapp_number varchar(20)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared("ALTER TABLE products DROP COLUMN IF EXISTS price_on_request")
            .await?;
        db.execute_unprepared("ALTER TABLE store_settings DROP COLUMN IF EXISTS whatsapp_number")
            .await?;
        Ok(())
    }
}
