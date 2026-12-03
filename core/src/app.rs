use std::path::Path;

use async_trait::async_trait;
use loco_rs::{
    app::{AppContext, Hooks, Initializer},
    bgworker::Queue,
    boot::{create_app, BootResult, StartMode},
    config::Config,
    controller::AppRoutes,
    environment::Environment,
    task::Tasks,
    Result,
};
use migration::Migrator;

use crate::{controllers, tasks, workers};

pub struct App;

#[async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        env!("CARGO_CRATE_NAME")
    }

    fn app_version() -> String {
        format!(
            "{} ({})",
            env!("CARGO_PKG_VERSION"),
            option_env!("BUILD_SHA").unwrap_or("dev")
        )
    }

    async fn boot(
        mode: StartMode,
        environment: &Environment,
        config: Config,
    ) -> Result<BootResult> {
        create_app::<Self, Migrator>(mode, environment, config).await
    }

    async fn initializers(_ctx: &AppContext) -> Result<Vec<Box<dyn Initializer>>> {
        Ok(vec![
            Box::new(workers::release_expired_orders::ReservationReaperInitializer),
            Box::new(workers::webhook_dispatcher::WebhookDispatcherInitializer),
            Box::new(controllers::admin::spa::AdminTrailingSlashInitializer),
        ])
    }

    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::with_default_routes()
            .add_route(controllers::storefront::routes())
            .add_route(controllers::storefront::auth::routes())
            .add_route(controllers::storefront::account::routes())
            .add_route(controllers::storefront::products::routes())
            .add_route(controllers::storefront::carts::routes())
            .add_route(controllers::storefront::checkout::routes())
            .add_route(controllers::storefront::webhooks::routes())
            .add_route(controllers::storefront::media::routes())
            .add_route(controllers::storefront::spa::routes())
            .add_route(controllers::admin::routes())
            .add_route(controllers::admin::audit_logs::routes())
            .add_route(controllers::admin::auth::routes())
            .add_route(controllers::admin::products::routes())
            .add_route(controllers::admin::collections::routes())
            .add_route(controllers::admin::manufacturers::routes())
            .add_route(controllers::admin::customers::routes())
            .add_route(controllers::admin::discounts::routes())
            .add_route(controllers::admin::media::routes())
            .add_route(controllers::admin::orders::routes())
            .add_route(controllers::admin::plugins::routes())
            .add_route(controllers::admin::mcp::routes())
            .add_route(controllers::admin::storefront_theme::routes())
            .add_route(controllers::admin::system::routes())
            .add_route(controllers::admin::webhooks::routes())
            .add_route(controllers::admin::spa::routes())
    }

    async fn connect_workers(_ctx: &AppContext, _queue: &Queue) -> Result<()> {
        Ok(())
    }

    fn register_tasks(tasks: &mut Tasks) {
        tasks.register(tasks::create_admin::CreateAdmin);
        tasks.register(tasks::release_expired_orders::ReleaseExpiredOrders);
    }

    async fn truncate(_ctx: &AppContext) -> Result<()> {
        Ok(())
    }

    async fn seed(_ctx: &AppContext, _base: &Path) -> Result<()> {
        Ok(())
    }
}
