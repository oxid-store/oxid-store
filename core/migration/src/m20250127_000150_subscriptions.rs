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
                CREATE TABLE IF NOT EXISTS subscription_plans (
                    id uuid PRIMARY KEY,
                    name varchar(150) NOT NULL,
                    variant_id uuid NOT NULL REFERENCES product_variants(id) ON DELETE RESTRICT,
                    price_cents bigint NOT NULL,
                    billing_interval varchar(8) NOT NULL,
                    is_active boolean NOT NULL DEFAULT true,
                    created_at timestamptz NOT NULL,
                    updated_at timestamptz NOT NULL
                );
                CREATE TABLE IF NOT EXISTS subscriptions (
                    id uuid PRIMARY KEY,
                    plan_id uuid NOT NULL REFERENCES subscription_plans(id) ON DELETE RESTRICT,
                    customer_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
                    status varchar(16) NOT NULL,
                    price_cents bigint NOT NULL,
                    billing_interval varchar(8) NOT NULL,
                    payment_plugin_id varchar(120),
                    current_period_end timestamptz NOT NULL,
                    cancel_at_period_end boolean NOT NULL DEFAULT false,
                    canceled_at timestamptz,
                    paused_at timestamptz,
                    created_at timestamptz NOT NULL,
                    updated_at timestamptz NOT NULL
                );
                CREATE INDEX IF NOT EXISTS idx_subscriptions_customer ON subscriptions(customer_id);
                CREATE INDEX IF NOT EXISTS idx_subscriptions_due ON subscriptions(status, current_period_end);
                CREATE TABLE IF NOT EXISTS subscription_orders (
                    order_id uuid PRIMARY KEY REFERENCES orders(id) ON DELETE CASCADE,
                    subscription_id uuid NOT NULL REFERENCES subscriptions(id) ON DELETE CASCADE,
                    cycle integer NOT NULL,
                    created_at timestamptz NOT NULL
                );
                CREATE INDEX IF NOT EXISTS idx_subscription_orders_sub ON subscription_orders(subscription_id);
                "#,
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "DROP TABLE IF EXISTS subscription_orders; DROP TABLE IF EXISTS subscriptions; DROP TABLE IF EXISTS subscription_plans;",
            )
            .await?;
        Ok(())
    }
}
