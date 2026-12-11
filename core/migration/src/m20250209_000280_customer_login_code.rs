use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            "ALTER TABLE store_settings
                 ADD COLUMN IF NOT EXISTS customer_login_mode varchar(10) NOT NULL DEFAULT 'password'",
        )
        .await?;
        db.execute_unprepared(
            "CREATE TABLE IF NOT EXISTS customer_login_codes (
                 id uuid PRIMARY KEY,
                 email varchar(255) NOT NULL,
                 code_hash text NOT NULL,
                 attempts integer NOT NULL DEFAULT 0,
                 expires_at timestamptz NOT NULL,
                 consumed_at timestamptz,
                 created_at timestamptz NOT NULL DEFAULT now()
             )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX IF NOT EXISTS idx_customer_login_codes_email ON customer_login_codes (email)",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared("DROP TABLE IF EXISTS customer_login_codes").await?;
        db.execute_unprepared("ALTER TABLE store_settings DROP COLUMN IF EXISTS customer_login_mode")
            .await?;
        Ok(())
    }
}
