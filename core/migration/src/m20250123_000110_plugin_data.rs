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
                CREATE TABLE IF NOT EXISTS plugin_data (
                    plugin_id uuid NOT NULL REFERENCES plugins(id) ON DELETE CASCADE,
                    key varchar(120) NOT NULL,
                    value jsonb NOT NULL,
                    size_bytes integer NOT NULL,
                    updated_at timestamptz NOT NULL,
                    PRIMARY KEY (plugin_id, key)
                );
                "#,
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS plugin_data")
            .await?;
        Ok(())
    }
}
