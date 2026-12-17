use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            "CREATE TABLE IF NOT EXISTS backup_settings (
                 id integer PRIMARY KEY,
                 enabled boolean NOT NULL DEFAULT false,
                 hour_utc integer NOT NULL DEFAULT 6,
                 keep integer NOT NULL DEFAULT 7,
                 password_encrypted text,
                 last_error text,
                 last_error_at timestamptz
             )",
        )
        .await?;
        db.execute_unprepared(
            "INSERT INTO backup_settings (id) VALUES (1) ON CONFLICT (id) DO NOTHING",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS backup_settings")
            .await?;
        Ok(())
    }
}
