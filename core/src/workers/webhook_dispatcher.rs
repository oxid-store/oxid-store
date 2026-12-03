use std::{sync::Arc, time::Duration};

use async_trait::async_trait;
use axum::Router as AxumRouter;
use loco_rs::{
    app::{AppContext, Initializer},
    Result,
};

use crate::services::{
    events::{self, EventSubscriber},
    webhooks::{self, WebhookEventSubscriber},
};

const POLL_INTERVAL: Duration = Duration::from_secs(2);
const EVENT_BATCH_SIZE: i64 = 50;
const DELIVERY_BATCH_SIZE: i64 = 20;

/// Initializer do Loco.rs que dispara o loop em background para drenar a fila transacional
/// de eventos de domínio (`domain_events`) e entregar webhooks de saída (`webhook_deliveries`)
/// usando `FOR UPDATE SKIP LOCKED` (seguro com múltiplos workers e reinicializações).
pub struct WebhookDispatcherInitializer;

#[async_trait]
impl Initializer for WebhookDispatcherInitializer {
    fn name(&self) -> String {
        "webhook-dispatcher".to_string()
    }

    async fn after_routes(&self, router: AxumRouter, ctx: &AppContext) -> Result<AxumRouter> {
        let worker_ctx = ctx.clone();
        let subscribers: Vec<Arc<dyn EventSubscriber>> = vec![Arc::new(WebhookEventSubscriber)];

        tokio::spawn(async move {
            let mut interval = tokio::time::interval(POLL_INTERVAL);
            loop {
                interval.tick().await;

                match events::fanout_pending_events(&worker_ctx, &subscribers, EVENT_BATCH_SIZE)
                    .await
                {
                    Ok(count) if count > 0 => {
                        tracing::debug!(
                            events_fanned_out = count,
                            "fanned out pending domain events"
                        );
                    }
                    Err(err) => {
                        tracing::error!(error = %err, "failed to fan out pending domain events");
                    }
                    _ => {}
                }

                match webhooks::process_due_deliveries(&worker_ctx, DELIVERY_BATCH_SIZE).await {
                    Ok(count) if count > 0 => {
                        tracing::debug!(
                            deliveries_processed = count,
                            "processed due outbound webhook deliveries"
                        );
                    }
                    Err(err) => {
                        tracing::error!(error = %err, "failed to process webhook deliveries");
                    }
                    _ => {}
                }
            }
        });

        Ok(router)
    }
}
