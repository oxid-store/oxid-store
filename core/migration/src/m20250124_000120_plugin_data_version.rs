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
                ALTER TABLE plugins ADD COLUMN IF NOT EXISTS data_version integer NOT NULL DEFAULT 1;
                CREATE TABLE IF NOT EXISTS plugin_data_snapshots (
                    plugin_id uuid NOT NULL REFERENCES plugins(id) ON DELETE CASCADE,
                    data_version integer NOT NULL,
                    rows jsonb NOT NULL,
                    taken_at timestamptz NOT NULL,
                    PRIMARY KEY (plugin_id, data_version)
                );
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
                DROP TABLE IF EXISTS plugin_data_snapshots;
                ALTER TABLE plugins DROP COLUMN IF EXISTS data_version;
                "#,
            )
            .await?;
        Ok(())
    }
}
