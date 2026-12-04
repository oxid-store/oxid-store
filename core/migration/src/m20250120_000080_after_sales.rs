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
                CREATE TABLE shipments (
                    id uuid PRIMARY KEY,
                    order_id uuid NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
                    carrier varchar(100) NOT NULL,
                    tracking_code varchar(100) NULL,
                    tracking_url varchar(500) NULL,
                    status varchar(20) NOT NULL,
                    external_id varchar(120) NULL,
                    shipped_at timestamptz NULL,
                    delivered_at timestamptz NULL,
                    created_at timestamptz NOT NULL,
                    updated_at timestamptz NOT NULL
                );
                CREATE INDEX idx_shipments_order ON shipments (order_id);
                CREATE TABLE return_requests (
                    id uuid PRIMARY KEY,
                    order_id uuid NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
                    status varchar(20) NOT NULL,
                    reason text NOT NULL,
                    store_note text NULL,
                    return_code varchar(100) NULL,
                    return_url varchar(500) NULL,
                    restocked boolean NOT NULL DEFAULT false,
                    created_at timestamptz NOT NULL,
                    updated_at timestamptz NOT NULL
                );
                CREATE INDEX idx_return_requests_order ON return_requests (order_id);
                CREATE INDEX idx_return_requests_status ON return_requests (status, created_at);
                CREATE TABLE return_items (
                    id uuid PRIMARY KEY,
                    return_id uuid NOT NULL REFERENCES return_requests(id) ON DELETE CASCADE,
                    order_item_id uuid NOT NULL REFERENCES order_items(id) ON DELETE CASCADE,
                    quantity integer NOT NULL CHECK (quantity > 0)
                );
                CREATE INDEX idx_return_items_return ON return_items (return_id);
                CREATE TABLE refunds (
                    id uuid PRIMARY KEY,
                    order_id uuid NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
                    return_id uuid NULL REFERENCES return_requests(id) ON DELETE SET NULL,
                    amount_cents bigint NOT NULL CHECK (amount_cents > 0),
                    method varchar(10) NOT NULL,
                    status varchar(10) NOT NULL,
                    external_id varchar(200) NULL,
                    note text NULL,
                    created_at timestamptz NOT NULL,
                    updated_at timestamptz NOT NULL
                );
                CREATE INDEX idx_refunds_order ON refunds (order_id);
                CREATE TABLE plugin_jobs (
                    id uuid PRIMARY KEY,
                    plugin_slug varchar(64) NOT NULL,
                    event_id uuid NOT NULL,
                    event_type varchar(60) NOT NULL,
                    payload jsonb NOT NULL,
                    status varchar(10) NOT NULL,
                    attempts integer NOT NULL DEFAULT 0,
                    next_attempt_at timestamptz NOT NULL,
                    last_error text NULL,
                    created_at timestamptz NOT NULL,
                    updated_at timestamptz NOT NULL
                );
                CREATE INDEX idx_plugin_jobs_due ON plugin_jobs (status, next_attempt_at);
                CREATE INDEX idx_plugin_jobs_plugin ON plugin_jobs (plugin_slug, created_at);
                CREATE TABLE plugin_schedules (
                    plugin_slug varchar(64) PRIMARY KEY,
                    last_run_at timestamptz NOT NULL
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
                "DROP TABLE IF EXISTS plugin_schedules, plugin_jobs, refunds, return_items, return_requests, shipments;",
            )
            .await?;
        Ok(())
    }
}
