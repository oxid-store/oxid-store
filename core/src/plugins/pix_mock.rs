use std::collections::HashMap;

use async_trait::async_trait;
use loco_rs::{Error, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::plugins::traits::{
    OrderPaymentContext, PaymentIntent, PaymentProvider, WebhookAction, WebhookResult,
};

/// Provider nativo de Pix Mock para validar o fluxo de checkout e webhook ponta a ponta.
pub struct PixMockProvider;

#[derive(Deserialize)]
struct PixMockWebhookPayload {
    external_id: String,
    event: String,
}

#[async_trait]
impl PaymentProvider for PixMockProvider {
    fn slug(&self) -> &'static str {
        "pix-mock"
    }

    async fn create_payment(
        &self,
        order_ctx: OrderPaymentContext,
        _config: Value,
    ) -> Result<PaymentIntent> {
        let external_id = format!("pix_mock_{}", Uuid::new_v4().simple());
        let amount_brl = format!("{:.2}", (order_ctx.total_cents as f64) / 100.0);

        // Payload EMV simulado (Pix Copia e Cola)
        let copy_paste = format!(
            "00020126580014BR.GOV.BCB.PIX0136{}520400005303986540{}5802BR5909OXIDSTORE6009SAOPAULO62150511{}6304MOCK",
            external_id, amount_brl, order_ctx.order_number
        );

        Ok(PaymentIntent {
            external_id: external_id.clone(),
            status: "pending_payment".to_string(),
            card_token: None,
            payload: json!({
                "method": "pix",
                "provider": "pix-mock",
                "external_id": external_id,
                "amount_cents": order_ctx.total_cents,
                "copy_paste": copy_paste,
                "qr_code_text": copy_paste,
                "webhook_hint": {
                    "url": "/api/v1/webhooks/plugins/pix-mock",
                    "example_body": {
                        "external_id": external_id,
                        "event": "payment.paid"
                    }
                }
            }),
        })
    }

    async fn handle_webhook(
        &self,
        _headers: HashMap<String, String>,
        body: Vec<u8>,
        _config: Value,
    ) -> Result<WebhookResult> {
        let payload: PixMockWebhookPayload = serde_json::from_slice(&body)
            .map_err(|e| Error::BadRequest(format!("invalid pix-mock webhook payload: {e}")))?;

        let action = match payload.event.as_str() {
            "payment.paid" => WebhookAction::MarkPaid,
            "payment.canceled" | "payment.expired" => WebhookAction::MarkCanceled,
            _ => WebhookAction::Ignore,
        };

        Ok(WebhookResult {
            external_id: payload.external_id,
            action,
        })
    }
}
