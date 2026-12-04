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
                ALTER TABLE store_settings
                    ADD COLUMN IF NOT EXISTS show_cookie_notice boolean NOT NULL DEFAULT true,
                    ADD COLUMN IF NOT EXISTS tracking_scripts jsonb NOT NULL DEFAULT '[]';
                CREATE TABLE legal_pages (
                    slug varchar(20) PRIMARY KEY,
                    title varchar(150) NOT NULL,
                    content text NOT NULL,
                    updated_at timestamptz NOT NULL
                );
                CREATE TABLE consent_records (
                    id uuid PRIMARY KEY,
                    visitor_id uuid NOT NULL,
                    user_id uuid NULL REFERENCES users(id) ON DELETE SET NULL,
                    analytics boolean NOT NULL,
                    marketing boolean NOT NULL,
                    policy_version varchar(40) NULL,
                    created_at timestamptz NOT NULL
                );
                CREATE INDEX idx_consent_records_visitor ON consent_records (visitor_id, created_at);
                CREATE INDEX idx_consent_records_user ON consent_records (user_id);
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
                DROP TABLE IF EXISTS consent_records;
                DROP TABLE IF EXISTS legal_pages;
                ALTER TABLE store_settings
                    DROP COLUMN IF EXISTS show_cookie_notice,
                    DROP COLUMN IF EXISTS tracking_scripts;
                "#,
            )
            .await?;
        Ok(())
    }
}
