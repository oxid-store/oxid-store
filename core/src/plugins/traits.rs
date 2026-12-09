use std::collections::HashMap;

use async_trait::async_trait;
use loco_rs::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

/// Card details typed in the checkout, handed to a payment plugin only while it creates the charge.
/// The core never stores them, never logs them and keeps them out of the audit log; `Debug` hides
/// every field so a stray `{:?}` cannot leak them.
#[derive(Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CardData {
    pub holder_name: String,
    pub number: String,
    pub expiry_month: String,
    pub expiry_year: String,
    pub cvv: String,
    /// The card holder's address, asked in the checkout when the order has no delivery address (a
    /// digital order). It wins over the delivery address.
    #[serde(default)]
    pub billing_zip: Option<String>,
    #[serde(default)]
    pub billing_number: Option<String>,
    #[serde(default)]
    pub billing_phone: Option<String>,
}

impl std::fmt::Debug for CardData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("CardData(hidden)")
    }
}

/// Where the payer lives, for gateways that ask for it with a card (zip code, street number, phone).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PayerAddress {
    pub zip: Option<String>,
    pub number: Option<String>,
    pub phone: Option<String>,
}

/// A gateway's stand-in for a card, used to charge a subscription again. Not logged.
#[derive(Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CardToken(pub String);

impl std::fmt::Debug for CardToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("CardToken(hidden)")
    }
}

/// Contexto owned do pedido passado aos plugins de pagamento.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OrderPaymentContext {
    pub order_id: Uuid,
    pub order_number: String,
    pub total_cents: i64,
    pub currency: String,
    pub customer_email: Option<String>,
    /// Who pays. `customer_document` is a valid CPF or CNPJ, digits only; both are `None` unless the
    /// plugin declared `requires_document`.
    #[serde(default)]
    pub customer_name: Option<String>,
    #[serde(default)]
    pub customer_document: Option<String>,
    /// One of the manifest's `payment_methods`, when the plugin declares any.
    #[serde(default)]
    pub payment_method: Option<String>,
    /// Today, `YYYY-MM-DD` (a plugin has no clock), for due dates.
    #[serde(default)]
    pub today: String,
    /// Only for a plugin whose `card_form` is on and a `credit_card` payment: the card the customer
    /// typed, already checked. Never stored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<CardData>,
    /// The customer's own address (not the store's), as the gateway wants it with a card payment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_ip: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payer_address: Option<PayerAddress>,
    /// The customer agreed to be charged again: return `card_token` if the gateway gives one.
    #[serde(default)]
    pub save_card: bool,
    /// A renewal: charge this saved card. There is no `card` and nobody is at the screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_token: Option<CardToken>,
}

/// Retorno padronizado de um gateway de pagamento (Pix QR Code, URL checkout, etc.).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PaymentIntent {
    pub external_id: String,
    pub status: String,
    pub payload: Value,
    /// Only when `save_card` was asked. Kept encrypted on the subscription, never in `payload`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_token: Option<CardToken>,
}

/// Resultado normalizado de um webhook processado por um plugin de pagamento.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WebhookResult {
    pub external_id: String,
    pub action: WebhookAction,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WebhookAction {
    MarkPaid,
    MarkCanceled,
    /// The gateway returned the money (a refund made in its own panel, for example).
    Refunded,
    /// The customer disputed the charge with the card issuer. The money is not lost yet.
    ChargebackOpened,
    Ignore,
}

/// Contrato de gateway de pagamento (implementado por providers nativos e, na Fase 5, por plugins Extism/Wasm).
#[async_trait]
pub trait PaymentProvider: Send + Sync {
    fn slug(&self) -> &'static str;

    async fn create_payment(
        &self,
        order_ctx: OrderPaymentContext,
        config: Value,
    ) -> Result<PaymentIntent>;

    async fn handle_webhook(
        &self,
        headers: HashMap<String, String>,
        body: Vec<u8>,
        config: Value,
    ) -> Result<WebhookResult>;
}

/// Simplified item for shipping quotes.
#[derive(Clone, Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ShippingItem {
    pub sku: String,
    pub quantity: i32,
    pub weight_grams: i32,
}

/// Cotação retornada por um provider de frete.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ShippingRate {
    pub service_code: String,
    pub service_name: String,
    pub price_cents: i64,
    pub estimated_days: i32,
}

/// Contrato de cálculo de frete (pronto para plugins Wasm na Fase 5).
#[async_trait]
pub trait ShippingProvider: Send + Sync {
    fn slug(&self) -> &'static str;

    async fn calculate_rates(
        &self,
        origin_zip: String,
        dest_zip: String,
        items: Vec<ShippingItem>,
        config: Value,
    ) -> Result<Vec<ShippingRate>>;
}

/// Endereço devolvido por um plugin do tipo `address` a partir do código postal.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AddressLookup {
    pub zip: String,
    pub street: String,
    #[serde(default)]
    pub complement: String,
    pub neighborhood: String,
    pub city: String,
    pub state: String,
}

/// Resultado de upload de mídia em um StorageProvider (local ou S3/R2/MinIO via Wasm).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoredObject {
    pub key: String,
    pub url: String,
}

/// Contrato de armazenamento de mídia (implementado por `local-storage` e plugins Wasm como `s3-storage`).
#[async_trait]
pub trait StorageProvider: Send + Sync {
    fn slug(&self) -> &'static str;

    async fn upload(
        &self,
        key: String,
        content_type: String,
        bytes: Vec<u8>,
        config: Value,
    ) -> Result<StoredObject>;

    async fn delete(&self, key: String, config: Value) -> Result<()>;
}
