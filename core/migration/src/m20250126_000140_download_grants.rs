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
                CREATE TABLE IF NOT EXISTS download_grants (
                    id uuid PRIMARY KEY,
                    order_id uuid NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
                    file_id uuid NOT NULL REFERENCES product_files(id) ON DELETE CASCADE,
                    download_count integer NOT NULL DEFAULT 0,
                    max_downloads integer NOT NULL,
                    last_download_at timestamptz,
                    revoked_at timestamptz,
                    created_at timestamptz NOT NULL,
                    UNIQUE (order_id, file_id)
                );
                CREATE INDEX IF NOT EXISTS idx_download_grants_order ON download_grants(order_id);
                "#,
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS download_grants;")
            .await?;
        Ok(())
    }
}
