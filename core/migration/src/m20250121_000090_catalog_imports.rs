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
                CREATE TABLE catalog_imports (
                    id uuid PRIMARY KEY,
                    source text NOT NULL,
                    status varchar(10) NOT NULL,
                    rows jsonb NOT NULL,
                    result jsonb NULL,
                    created_by varchar(255) NOT NULL,
                    created_at timestamptz NOT NULL,
                    updated_at timestamptz NOT NULL,
                    applied_at timestamptz NULL
                );
                CREATE INDEX idx_catalog_imports_created ON catalog_imports (created_at);
                CREATE TABLE catalog_import_changes (
                    id uuid PRIMARY KEY,
                    import_id uuid NOT NULL REFERENCES catalog_imports(id) ON DELETE CASCADE,
                    position integer NOT NULL,
                    action varchar(20) NOT NULL,
                    product_id uuid NOT NULL,
                    variant_id uuid NULL,
                    before jsonb NOT NULL,
                    after jsonb NOT NULL
                );
                CREATE INDEX idx_catalog_import_changes_import ON catalog_import_changes (import_id, position);
                "#,
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS catalog_import_changes, catalog_imports;")
            .await?;
        Ok(())
    }
}
