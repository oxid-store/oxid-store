use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // A coupon with no rows here applies to the whole cart, as before.
        // `target` is a product id, a collection id or a tag slug, by `kind`.
        manager
            .get_connection()
            .execute_unprepared(
                "CREATE TABLE IF NOT EXISTS coupon_scopes ( \
                     discount_id uuid NOT NULL REFERENCES discounts(id) ON DELETE CASCADE, \
                     kind varchar(16) NOT NULL CHECK (kind IN ('product', 'tag', 'collection')), \
                     target varchar(80) NOT NULL, \
                     PRIMARY KEY (discount_id, kind, target) \
                 );",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE IF EXISTS coupon_scopes;")
            .await?;
        Ok(())
    }
}
