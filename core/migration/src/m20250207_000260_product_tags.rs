use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "CREATE TABLE IF NOT EXISTS product_tags ( \
                     product_id uuid NOT NULL REFERENCES products(id) ON DELETE CASCADE, \
                     slug varchar(80) NOT NULL, \
                     name varchar(60) NOT NULL, \
                     PRIMARY KEY (product_id, slug) \
                 ); \
                 CREATE INDEX IF NOT EXISTS idx_product_tags_slug ON product_tags (slug);",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS product_tags;")
            .await?;
        Ok(())
    }
}
