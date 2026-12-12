use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Reviews are opt-in: the setting starts off, so an updated store shows nothing new until
        // the owner turns it on. One review per customer and product (UNIQUE); a review only
        // appears in the store once its status is `approved`.
        manager
            .get_connection()
            .execute_unprepared(
                "ALTER TABLE store_settings ADD COLUMN IF NOT EXISTS reviews_enabled boolean NOT NULL DEFAULT false; \
                 CREATE TABLE IF NOT EXISTS product_reviews ( \
                     id uuid PRIMARY KEY, \
                     product_id uuid NOT NULL REFERENCES products(id) ON DELETE CASCADE, \
                     customer_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE, \
                     order_id uuid NULL REFERENCES orders(id) ON DELETE SET NULL, \
                     rating integer NOT NULL CHECK (rating BETWEEN 1 AND 5), \
                     title varchar(120) NULL, \
                     body text NOT NULL, \
                     status varchar(16) NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'approved', 'rejected')), \
                     owner_reply text NULL, \
                     created_at timestamptz NOT NULL DEFAULT now(), \
                     updated_at timestamptz NOT NULL DEFAULT now(), \
                     moderated_at timestamptz NULL, \
                     CONSTRAINT uq_product_reviews_product_customer UNIQUE (product_id, customer_id) \
                 ); \
                 CREATE INDEX IF NOT EXISTS idx_product_reviews_product_status ON product_reviews (product_id, status, created_at DESC); \
                 CREATE INDEX IF NOT EXISTS idx_product_reviews_status_created ON product_reviews (status, created_at DESC); \
                 CREATE INDEX IF NOT EXISTS idx_product_reviews_customer ON product_reviews (customer_id); \
                 CREATE TABLE IF NOT EXISTS review_images ( \
                     id uuid PRIMARY KEY, \
                     review_id uuid NOT NULL REFERENCES product_reviews(id) ON DELETE CASCADE, \
                     storage_provider varchar(100) NOT NULL, \
                     storage_key text NOT NULL, \
                     url text NOT NULL, \
                     position integer NOT NULL DEFAULT 0, \
                     created_at timestamptz NOT NULL DEFAULT now() \
                 ); \
                 CREATE INDEX IF NOT EXISTS idx_review_images_review ON review_images (review_id, position);",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "DROP TABLE IF EXISTS review_images; \
                 DROP TABLE IF EXISTS product_reviews; \
                 ALTER TABLE store_settings DROP COLUMN IF EXISTS reviews_enabled;",
            )
            .await?;
        Ok(())
    }
}
