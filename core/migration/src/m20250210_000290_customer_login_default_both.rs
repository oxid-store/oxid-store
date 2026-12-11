use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            "ALTER TABLE store_settings ALTER COLUMN customer_login_mode SET DEFAULT 'both'",
        )
        .await?;
        db.execute_unprepared(
            "UPDATE store_settings SET customer_login_mode = 'both' WHERE customer_login_mode = 'password'",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            "ALTER TABLE store_settings ALTER COLUMN customer_login_mode SET DEFAULT 'password'",
        )
        .await?;
        Ok(())
    }
}
