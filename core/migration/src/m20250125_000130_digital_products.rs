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
                    ADD COLUMN IF NOT EXISTS product_type varchar(16) NOT NULL DEFAULT 'physical';
                CREATE TABLE IF NOT EXISTS product_files (
                    id uuid PRIMARY KEY,
                    product_id uuid NOT NULL REFERENCES products(id) ON DELETE CASCADE,
                    file_name varchar(255) NOT NULL,
                    content_type varchar(120) NOT NULL,
                    size_bytes bigint NOT NULL,
                    sha256 varchar(64) NOT NULL,
                    created_at timestamptz NOT NULL
                );
                CREATE INDEX IF NOT EXISTS idx_product_files_product ON product_files(product_id);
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
                DROP TABLE IF EXISTS product_files;
                ALTER TABLE products DROP COLUMN IF EXISTS product_type;
                "#,
            )
            .await?;
        Ok(())
    }
}
