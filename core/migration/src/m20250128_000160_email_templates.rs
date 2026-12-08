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
                ALTER TABLE store_settings ADD COLUMN IF NOT EXISTS brand_color text;
                ALTER TABLE store_settings ADD COLUMN IF NOT EXISTS logo_url text;
                CREATE TABLE IF NOT EXISTS email_templates (
                    key text PRIMARY KEY,
                    subject text NOT NULL,
                    body text NOT NULL,
                    updated_at timestamptz NOT NULL
                );
                "#,
            )
            .await?;
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
