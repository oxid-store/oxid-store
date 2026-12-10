use std::time::Duration;

use async_trait::async_trait;
use axum::Router as AxumRouter;
use loco_rs::{
    app::{AppContext, Initializer},
    Result,
};

use crate::services::checkout;

/// Initializer do Loco.rs que dispara um loop assíncrono em background (a cada 60s)
/// para liberar reservas de estoque de pedidos não pagos expirados (zero dependência de Redis).
pub struct ReservationReaperInitializer;

#[async_trait]
impl Initializer for ReservationReaperInitializer {
    fn name(&self) -> String {
        "reservation-reaper".to_string()
    }

    async fn after_routes(&self, router: AxumRouter, ctx: &AppContext) -> Result<AxumRouter> {
        let worker_ctx = ctx.clone();

        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(60));
            loop {
                interval.tick().await;
                match checkout::release_expired_reservations(&worker_ctx).await {
                    Ok(count) if count > 0 => {
                        tracing::info!(
                            released_orders = count,
                            "released expired order stock reservations"
                        );
                    }
                    Err(err) => {
                        tracing::error!(error = %err, "failed to release expired reservations");
                    }
                    _ => {}
                }
            }
        });

        // Renewals: create the order a few days before a period ends, and close what is not paid.
        let renewal_ctx = ctx.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(300));
            loop {
                interval.tick().await;
                match crate::services::subscriptions::tick(&renewal_ctx).await {
                    Ok(count) if count > 0 => tracing::info!(changed = count, "subscriptions updated"),
                    Err(err) => tracing::error!(error = %err, "subscription renewal pass failed"),
                    _ => {}
                }
                match crate::services::reports::send_alert_digest(&renewal_ctx).await {
                    Ok(count) if count > 0 => {
                        tracing::info!(recipients = count, "alert digest queued")
                    }
                    Err(err) => tracing::error!(error = %err, "alert digest pass failed"),
                    _ => {}
                }
            }
        });

        Ok(router)
    }
}
