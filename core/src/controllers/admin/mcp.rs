use axum::{
    extract::Path,
    http::{header::AUTHORIZATION, HeaderMap, StatusCode},
    response::IntoResponse,
};
use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    plugins::manager as plugin_manager,
    services::{
        api_tokens::{self, CreateApiTokenInput},
        auth::AuthAdmin,
        catalog::{
            self, CreateProductInput, CreateVariantInput, ListProductsFilter, UpdateProductInput,
            UpdateVariantInput,
        },
        checkout::{self, ListOrdersFilter},
        collections::{self, CreateCollectionInput},
        customers::{self, ListCustomersFilter},
        discounts::{self, CreateDiscountInput},
        media::{self, ListMediaFilter},
    },
};

#[derive(Deserialize)]
struct JsonRpcRequest {
    #[allow(dead_code)]
    jsonrpc: Option<String>,
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

#[derive(Serialize)]
struct JsonRpcResponse {
    jsonrpc: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<Value>,
}

fn ok_rpc(id: Option<Value>, result: Value) -> Response {
    (
        StatusCode::OK,
        axum::Json(JsonRpcResponse {
            jsonrpc: "2.0",
            id,
            result: Some(result),
            error: None,
        }),
    )
        .into_response()
}

fn err_rpc(id: Option<Value>, code: i32, message: impl Into<String>) -> Response {
    (
        StatusCode::OK,
        axum::Json(JsonRpcResponse {
            jsonrpc: "2.0",
            id,
            result: None,
            error: Some(json!({ "code": code, "message": message.into() })),
        }),
    )
        .into_response()
}

fn tool_def(name: &str, scope: &str, description: &str, schema: Value) -> (String, Value) {
    (
        scope.to_string(),
        json!({
            "name": name,
            "description": description,
            "inputSchema": schema,
        }),
    )
}

fn all_tools() -> Vec<(String, Value)> {
    vec![
        tool_def(
            "get_dashboard_stats",
            "orders",
            "Retorna métricas atuais da loja: receita paga em centavos, total de pedidos, produtos ativos e SKUs com estoque baixo.",
            json!({ "type": "object", "properties": {} }),
        ),
        tool_def(
            "list_products",
            "catalog",
            "Lista produtos da loja (incluindo rascunhos) com filtros opcionais de status, busca e coleção.",
            json!({
                "type": "object",
                "properties": {
                    "status": { "type": "string", "enum": ["draft", "active", "archived"] },
                    "search": { "type": "string" },
                    "collection": { "type": "string", "description": "Slug da coleção" },
                    "page": { "type": "integer", "default": 1 },
                    "per_page": { "type": "integer", "default": 20 }
                }
            }),
        ),
        tool_def(
            "get_product",
            "catalog",
            "Retorna os detalhes completos de um produto pelo UUID (SKUs, imagens, coleções e SEO).",
            json!({
                "type": "object",
                "required": ["id"],
                "properties": { "id": { "type": "string", "format": "uuid" } }
            }),
        ),
        tool_def(
            "create_product",
            "catalog",
            "Cria um novo produto no catálogo.",
            json!({
                "type": "object",
                "required": ["title"],
                "properties": {
                    "title": { "type": "string" },
                    "slug": { "type": "string" },
                    "description": { "type": "string" },
                    "brand": { "type": "string" },
                    "seo_title": { "type": "string" },
                    "seo_description": { "type": "string" },
                    "status": { "type": "string", "enum": ["draft", "active", "archived"], "default": "draft" },
                    "collection_ids": { "type": "array", "items": { "type": "string" } }
                }
            }),
        ),
        tool_def(
            "update_product",
            "catalog",
            "Atualiza dados, status, SEO ou coleções de um produto existente.",
            json!({
                "type": "object",
                "required": ["id"],
                "properties": {
                    "id": { "type": "string", "format": "uuid" },
                    "title": { "type": "string" },
                    "slug": { "type": "string" },
                    "description": { "type": "string" },
                    "brand": { "type": "string" },
                    "seo_title": { "type": "string" },
                    "seo_description": { "type": "string" },
                    "status": { "type": "string", "enum": ["draft", "active", "archived"] },
                    "collection_ids": { "type": "array", "items": { "type": "string" } }
                }
            }),
        ),
        tool_def(
            "add_variant",
            "catalog",
            "Adiciona um novo SKU (variação) a um produto. Valores monetários sempre em centavos (ex.: 12990 = R$ 129,90).",
            json!({
                "type": "object",
                "required": ["product_id", "sku", "title", "price_cents"],
                "properties": {
                    "product_id": { "type": "string", "format": "uuid" },
                    "sku": { "type": "string" },
                    "title": { "type": "string" },
                    "price_cents": { "type": "integer", "description": "Preço em centavos (i64)" },
                    "compare_at_price_cents": { "type": "integer" },
                    "stock_quantity": { "type": "integer", "default": 0 },
                    "weight_grams": { "type": "integer", "default": 0 },
                    "image_url": { "type": "string", "description": "URL da imagem específica desta variação" }
                }
            }),
        ),
        tool_def(
            "update_variant",
            "catalog",
            "Atualiza preço (em centavos), estoque, imagem ou dimensões de um SKU.",
            json!({
                "type": "object",
                "required": ["product_id", "variant_id"],
                "properties": {
                    "product_id": { "type": "string", "format": "uuid" },
                    "variant_id": { "type": "string", "format": "uuid" },
                    "sku": { "type": "string" },
                    "title": { "type": "string" },
                    "price_cents": { "type": "integer" },
                    "compare_at_price_cents": { "type": "integer" },
                    "stock_quantity": { "type": "integer" },
                    "weight_grams": { "type": "integer" },
                    "image_url": { "type": "string" }
                }
            }),
        ),
        tool_def(
            "list_collections",
            "catalog",
            "Lista todas as coleções/categorias cadastradas.",
            json!({ "type": "object", "properties": {} }),
        ),
        tool_def(
            "create_collection",
            "catalog",
            "Cria uma nova coleção/categoria.",
            json!({
                "type": "object",
                "required": ["name"],
                "properties": {
                    "name": { "type": "string" },
                    "slug": { "type": "string" },
                    "description": { "type": "string" },
                    "position": { "type": "integer", "default": 0 }
                }
            }),
        ),
        tool_def(
            "list_media",
            "catalog",
            "Lista as imagens disponíveis na Galeria de Mídia (S3/R2/MinIO ou storage local) com seus IDs e URLs públicas.",
            json!({
                "type": "object",
                "properties": {
                    "page": { "type": "integer", "default": 1 },
                    "per_page": { "type": "integer", "default": 40 }
                }
            }),
        ),
        tool_def(
            "attach_product_image",
            "catalog",
            "Vincula uma imagem já existente na Galeria de Mídia (via media_id retornado por list_media) a um produto.",
            json!({
                "type": "object",
                "required": ["product_id", "media_id"],
                "properties": {
                    "product_id": { "type": "string", "format": "uuid" },
                    "media_id": { "type": "string", "format": "uuid" },
                    "position": { "type": "integer", "default": 0, "description": "Ordem da foto na galeria do produto (0 = capa)" }
                }
            }),
        ),
        tool_def(
            "list_orders",
            "orders",
            "Lista pedidos da loja com filtro opcional por status.",
            json!({
                "type": "object",
                "properties": {
                    "status": { "type": "string", "enum": ["pending_payment", "paid", "processing", "shipped", "delivered", "canceled"] },
                    "page": { "type": "integer", "default": 1 },
                    "per_page": { "type": "integer", "default": 20 }
                }
            }),
        ),
        tool_def(
            "get_order",
            "orders",
            "Retorna todos os detalhes de um pedido pelo UUID.",
            json!({
                "type": "object",
                "required": ["id"],
                "properties": { "id": { "type": "string", "format": "uuid" } }
            }),
        ),
        tool_def(
            "update_order_status",
            "orders",
            "Atualiza o status de um pedido (se cancelar um pending_payment, libera reserva de estoque automaticamente).",
            json!({
                "type": "object",
                "required": ["id", "status"],
                "properties": {
                    "id": { "type": "string", "format": "uuid" },
                    "status": { "type": "string", "enum": ["pending_payment", "paid", "processing", "shipped", "delivered", "canceled"] }
                }
            }),
        ),
        tool_def(
            "list_customers",
            "customers",
            "Lista clientes cadastrados com contagem de pedidos e total gasto.",
            json!({
                "type": "object",
                "properties": {
                    "search": { "type": "string" },
                    "page": { "type": "integer", "default": 1 },
                    "per_page": { "type": "integer", "default": 25 }
                }
            }),
        ),
        tool_def(
            "get_customer",
            "customers",
            "Retorna perfil completo e histórico de pedidos de um cliente pelo UUID.",
            json!({
                "type": "object",
                "required": ["id"],
                "properties": { "id": { "type": "string", "format": "uuid" } }
            }),
        ),
        tool_def(
            "list_discounts",
            "discounts",
            "Lista todos os cupons de desconto e seus contadores de uso.",
            json!({ "type": "object", "properties": {} }),
        ),
        tool_def(
            "create_discount",
            "discounts",
            "Cria um cupom de desconto (percentage 1..100, fixed_amount em centavos ou free_shipping).",
            json!({
                "type": "object",
                "required": ["code", "name", "discount_type", "value"],
                "properties": {
                    "code": { "type": "string" },
                    "name": { "type": "string" },
                    "discount_type": { "type": "string", "enum": ["percentage", "fixed_amount", "free_shipping"] },
                    "value": { "type": "integer" },
                    "min_order_cents": { "type": "integer", "default": 0 },
                    "max_uses": { "type": "integer" }
                }
            }),
        ),
        tool_def(
            "list_plugins",
            "plugins",
            "Lista os plugins Wasm (Extism) instalados, seus tipos, permissões e status.",
            json!({ "type": "object", "properties": {} }),
        ),
        tool_def(
            "toggle_plugin",
            "plugins",
            "Ativa ou desativa um plugin Wasm em tempo de execução.",
            json!({
                "type": "object",
                "required": ["slug", "is_active"],
                "properties": {
                    "slug": { "type": "string" },
                    "is_active": { "type": "boolean" }
                }
            }),
        ),
    ]
}

fn required_scope_for_tool(name: &str) -> Option<&'static str> {
    match name {
        "get_dashboard_stats" | "list_orders" | "get_order" | "update_order_status" => {
            Some("orders")
        }
        "list_products"
        | "get_product"
        | "create_product"
        | "update_product"
        | "add_variant"
        | "update_variant"
        | "list_collections"
        | "create_collection"
        | "list_media"
        | "attach_product_image" => Some("catalog"),
        "list_customers" | "get_customer" => Some("customers"),
        "list_discounts" | "create_discount" => Some("discounts"),
        "list_plugins" | "toggle_plugin" => Some("plugins"),
        _ => None,
    }
}

async fn read_doc_file(filename: &str, fallback: &str) -> String {
    let candidates = [
        format!("../docs/{filename}"),
        format!("/app/docs/{filename}"),
        format!("docs/{filename}"),
    ];
    for p in candidates {
        if let Ok(content) = tokio::fs::read_to_string(&p).await {
            return content;
        }
    }
    fallback.to_string()
}

async fn execute_tool(ctx: &AppContext, name: &str, args: Value) -> Result<Value> {
    match name {
        "get_dashboard_stats" => Ok(serde_json::to_value(
            checkout::get_dashboard_stats(ctx).await?,
        )?),
        "list_products" => {
            let filter: ListProductsFilter = serde_json::from_value(args)
                .map_err(|e| Error::BadRequest(format!("invalid args: {e}")))?;
            Ok(serde_json::to_value(
                catalog::list_products(ctx, false, filter).await?,
            )?)
        }
        "get_product" => {
            let id: Uuid = serde_json::from_value(args["id"].clone())
                .map_err(|_| Error::BadRequest("valid UUID 'id' is required".to_string()))?;
            Ok(serde_json::to_value(catalog::get_product_by_id(ctx, id).await?)?)
        }
        "create_product" => {
            let input: CreateProductInput = serde_json::from_value(args)
                .map_err(|e| Error::BadRequest(format!("invalid args: {e}")))?;
            Ok(serde_json::to_value(catalog::create_product(ctx, input).await?)?)
        }
        "update_product" => {
            let id: Uuid = serde_json::from_value(args["id"].clone())
                .map_err(|_| Error::BadRequest("valid UUID 'id' is required".to_string()))?;
            let input: UpdateProductInput = serde_json::from_value(args)
                .map_err(|e| Error::BadRequest(format!("invalid args: {e}")))?;
            Ok(serde_json::to_value(
                catalog::update_product(ctx, id, input).await?,
            )?)
        }
        "add_variant" => {
            let product_id: Uuid = serde_json::from_value(args["product_id"].clone())
                .map_err(|_| Error::BadRequest("valid UUID 'product_id' is required".to_string()))?;
            let input: CreateVariantInput = serde_json::from_value(args)
                .map_err(|e| Error::BadRequest(format!("invalid args: {e}")))?;
            Ok(serde_json::to_value(
                catalog::create_variant(ctx, product_id, input).await?,
            )?)
        }
        "update_variant" => {
            let product_id: Uuid = serde_json::from_value(args["product_id"].clone())
                .map_err(|_| Error::BadRequest("valid UUID 'product_id' is required".to_string()))?;
            let variant_id: Uuid = serde_json::from_value(args["variant_id"].clone())
                .map_err(|_| Error::BadRequest("valid UUID 'variant_id' is required".to_string()))?;
            let input: UpdateVariantInput = serde_json::from_value(args)
                .map_err(|e| Error::BadRequest(format!("invalid args: {e}")))?;
            Ok(serde_json::to_value(
                catalog::update_variant(ctx, product_id, variant_id, input).await?,
            )?)
        }
        "list_collections" => Ok(serde_json::to_value(
            collections::list_collections(ctx).await?,
        )?),
        "create_collection" => {
            let input: CreateCollectionInput = serde_json::from_value(args)
                .map_err(|e| Error::BadRequest(format!("invalid args: {e}")))?;
            Ok(serde_json::to_value(
                collections::create_collection(ctx, input).await?,
            )?)
        }
        "list_media" => {
            let filter: ListMediaFilter = serde_json::from_value(args)
                .map_err(|e| Error::BadRequest(format!("invalid args: {e}")))?;
            Ok(serde_json::to_value(media::list_media(ctx, filter).await?)?)
        }
        "attach_product_image" => {
            let product_id: Uuid = serde_json::from_value(args["product_id"].clone())
                .map_err(|_| Error::BadRequest("valid UUID 'product_id' is required".to_string()))?;
            let media_id: Uuid = serde_json::from_value(args["media_id"].clone())
                .map_err(|_| Error::BadRequest("valid UUID 'media_id' is required".to_string()))?;
            let position = args
                .get("position")
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as i32;
            Ok(serde_json::to_value(
                catalog::attach_media_to_product(ctx, product_id, media_id, position).await?,
            )?)
        }
        "list_orders" => {
            let filter: ListOrdersFilter = serde_json::from_value(args)
                .map_err(|e| Error::BadRequest(format!("invalid args: {e}")))?;
            Ok(serde_json::to_value(
                checkout::list_orders(ctx, None, filter).await?,
            )?)
        }
        "get_order" => {
            let id: Uuid = serde_json::from_value(args["id"].clone())
                .map_err(|_| Error::BadRequest("valid UUID 'id' is required".to_string()))?;
            Ok(serde_json::to_value(checkout::get_order_by_id(ctx, id).await?)?)
        }
        "update_order_status" => {
            let id: Uuid = serde_json::from_value(args["id"].clone())
                .map_err(|_| Error::BadRequest("valid UUID 'id' is required".to_string()))?;
            let status = args["status"]
                .as_str()
                .ok_or_else(|| Error::BadRequest("'status' is required".to_string()))?
                .to_string();
            Ok(serde_json::to_value(
                checkout::update_order_status(ctx, id, status).await?,
            )?)
        }
        "list_customers" => {
            let filter: ListCustomersFilter = serde_json::from_value(args)
                .map_err(|e| Error::BadRequest(format!("invalid args: {e}")))?;
            Ok(serde_json::to_value(
                customers::list_customers(ctx, filter).await?,
            )?)
        }
        "get_customer" => {
            let id: Uuid = serde_json::from_value(args["id"].clone())
                .map_err(|_| Error::BadRequest("valid UUID 'id' is required".to_string()))?;
            Ok(serde_json::to_value(
                customers::get_customer_detail(ctx, id).await?,
            )?)
        }
        "list_discounts" => Ok(serde_json::to_value(discounts::list_discounts(ctx).await?)?),
        "create_discount" => {
            let input: CreateDiscountInput = serde_json::from_value(args)
                .map_err(|e| Error::BadRequest(format!("invalid args: {e}")))?;
            Ok(serde_json::to_value(
                discounts::create_discount(ctx, input).await?,
            )?)
        }
        "list_plugins" => Ok(serde_json::to_value(
            plugin_manager::list_plugins(ctx).await?,
        )?),
        "toggle_plugin" => {
            let slug = args["slug"]
                .as_str()
                .ok_or_else(|| Error::BadRequest("'slug' is required".to_string()))?;
            let is_active = args["is_active"]
                .as_bool()
                .ok_or_else(|| Error::BadRequest("'is_active' boolean is required".to_string()))?;
            Ok(serde_json::to_value(
                plugin_manager::toggle_plugin(ctx, slug, is_active).await?,
            )?)
        }
        other => Err(Error::BadRequest(format!("unknown MCP tool '{other}'"))),
    }
}

/// Endpoint MCP Streamable HTTP (JSON-RPC 2.0): `POST /api/v1/mcp`
async fn mcp_endpoint(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Json(req): Json<JsonRpcRequest>,
) -> Result<Response> {
    let auth_header = headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| Error::Unauthorized("missing Authorization Bearer MCP token".to_string()))?;

    let raw_token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| Error::Unauthorized("expected Bearer token".to_string()))?;

    let token_meta = api_tokens::verify_mcp_token(&ctx, raw_token).await?;

    match req.method.as_str() {
        "initialize" => Ok(ok_rpc(
            req.id,
            json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {
                    "tools": {},
                    "resources": {}
                },
                "serverInfo": {
                    "name": "oxidstore",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }),
        )),
        "notifications/initialized" => Ok(StatusCode::ACCEPTED.into_response()),
        "ping" => Ok(ok_rpc(req.id, json!({}))),
        "tools/list" => {
            let allowed: Vec<Value> = all_tools()
                .into_iter()
                .filter(|(scope, _)| token_meta.scopes.contains(scope))
                .map(|(_, def)| def)
                .collect();
            Ok(ok_rpc(req.id, json!({ "tools": allowed })))
        }
        "tools/call" => {
            let Some(name) = req.params.get("name").and_then(|v| v.as_str()) else {
                return Ok(err_rpc(req.id, -32602, "missing tool 'name'"));
            };
            let Some(scope) = required_scope_for_tool(name) else {
                return Ok(err_rpc(req.id, -32601, format!("unknown tool '{name}'")));
            };
            if !token_meta.scopes.iter().any(|s| s == scope) {
                return Ok(err_rpc(
                    req.id,
                    -32003,
                    format!("token does not have required scope '{scope}'"),
                ));
            }
            let args = req
                .params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));

            match execute_tool(&ctx, name, args).await {
                Ok(data) => {
                    let pretty = serde_json::to_string_pretty(&data).unwrap_or_default();
                    Ok(ok_rpc(
                        req.id,
                        json!({
                            "content": [{ "type": "text", "text": pretty }],
                            "isError": false
                        }),
                    ))
                }
                Err(err) => Ok(ok_rpc(
                    req.id,
                    json!({
                        "content": [{ "type": "text", "text": format!("Error: {err}") }],
                        "isError": true
                    }),
                )),
            }
        }
        "resources/list" => Ok(ok_rpc(
            req.id,
            json!({
                "resources": [
                    {
                        "uri": "oxidstore://docs/storefront-guide",
                        "name": "Storefront Development Guide",
                        "description": "Guia completo da API Headless para construir storefronts customizadas no OxidStore.",
                        "mimeType": "text/markdown"
                    },
                    {
                        "uri": "oxidstore://docs/ai-mcp-guide",
                        "name": "AI & MCP Administration Guide",
                        "description": "Guia de conexão e operação do OxidStore via Antigravity, Claude Code e OpenCode.",
                        "mimeType": "text/markdown"
                    }
                ]
            }),
        )),
        "resources/read" => {
            let uri = req
                .params
                .get("uri")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            let (text, found) = match uri {
                "oxidstore://docs/storefront-guide" => (
                    read_doc_file(
                        "STOREFRONT_GUIDE.md",
                        "# OxidStore Storefront Guide\nUse /api/v1/storefront/* with integer cents (i64).",
                    )
                    .await,
                    true,
                ),
                "oxidstore://docs/ai-mcp-guide" => (
                    read_doc_file(
                        "AI_MCP_GUIDE.md",
                        "# OxidStore AI MCP Guide\nConnect via POST /api/v1/mcp with Bearer oxid_mcp_... token.",
                    )
                    .await,
                    true,
                ),
                _ => (String::new(), false),
            };
            if !found {
                return Ok(err_rpc(req.id, -32602, format!("unknown resource '{uri}'")));
            }
            Ok(ok_rpc(
                req.id,
                json!({
                    "contents": [{
                        "uri": uri,
                        "mimeType": "text/markdown",
                        "text": text
                    }]
                }),
            ))
        }
        other => Ok(err_rpc(
            req.id,
            -32601,
            format!("method '{other}' not supported"),
        )),
    }
}

// --- Admin Token Management Endpoints ---
async fn list_tokens(_admin: AuthAdmin, State(ctx): State<AppContext>) -> Result<Response> {
    let tokens = api_tokens::list_tokens(&ctx).await?;
    format::json(tokens)
}

async fn create_token(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Json(input): Json<CreateApiTokenInput>,
) -> Result<Response> {
    let created = api_tokens::create_token(&ctx, input).await?;
    format::json(created)
}

async fn revoke_token(
    _admin: AuthAdmin,
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    api_tokens::revoke_token(&ctx, id).await?;
    format::empty()
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/api/v1/mcp", post(mcp_endpoint))
        .add("/api/v1/admin/ai/tokens", get(list_tokens))
        .add("/api/v1/admin/ai/tokens", post(create_token))
        .add("/api/v1/admin/ai/tokens/{id}", delete(revoke_token))
}
