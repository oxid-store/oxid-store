use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            "ALTER TABLE store_settings ADD COLUMN IF NOT EXISTS price_request_url varchar(500)",
        )
        .await?;
        // Stores that already had a WhatsApp number keep the same chat, now as a link.
        db.execute_unprepared(
            "UPDATE store_settings
                SET price_request_url = 'https://wa.me/' || whatsapp_number
              WHERE price_request_url IS NULL
                AND whatsapp_number IS NOT NULL
                AND whatsapp_number <> ''",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("ALTER TABLE store_settings DROP COLUMN IF EXISTS price_request_url")
            .await?;
        Ok(())
    }
}
