# OxidStore — AI Administration Guide (Native MCP Server)

**OxidStore** ships with a built-in **Model Context Protocol (MCP) Server** at `POST /api/v1/mcp` (JSON-RPC 2.0 over HTTP). You can administer your store directly from **Antigravity**, **Claude Code**, **OpenCode**, **Cursor**, or any MCP-compatible client.

---

## 1. Generating an MCP Token

1. Open the Admin Panel at `/admin/ai`.
2. Create a new token with a descriptive name (e.g., `Claude Code - Laptop`) and pick the exact scopes you want to grant:
   - `catalog`: read & manage products, SKUs/variants, collections, media library, and store settings
   - `orders`: view dashboard metrics, inspect orders, and update order statuses
   - `customers`: list and inspect customer profiles & order history
   - `discounts`: list and create discount coupons
   - `plugins`: list and enable/disable Wasm plugins
3. Copy the token (`oxid_mcp_...`) immediately — it is displayed only once and stored strictly as a SHA-256 hash in PostgreSQL.

---

## 2. Connecting Your AI Agent

### Claude Code (CLI)
```bash
claude mcp add --transport http oxidstore http://localhost:5150/api/v1/mcp \
  --header "Authorization: Bearer YOUR_OXID_MCP_TOKEN"
```

### Antigravity / OpenCode / Cursor (`mcp.json`)
```json
{
  "mcpServers": {
    "oxidstore": {
      "url": "http://localhost:5150/api/v1/mcp",
      "headers": {
        "Authorization": "Bearer YOUR_OXID_MCP_TOKEN"
      }
    }
  }
}
```

---

## 3. Available MCP Tools

- **Dashboard & Orders (`orders`):** `get_dashboard_stats`, `list_orders`, `get_order`, `update_order_status`
- **Catalog, Media & Settings (`catalog`):** `list_products`, `get_product`, `create_product`, `update_product`, `add_variant`, `update_variant`, `list_collections`, `create_collection`, `list_media`, `attach_product_image`, `get_store_settings`, `update_store_settings`
- **Customers (`customers`):** `list_customers`, `get_customer`
- **Discounts (`discounts`):** `list_discounts`, `create_discount`
- **Plugins (`plugins`):** `list_plugins`, `toggle_plugin`

> **Money Rule for AI Agents:** All `*_cents` arguments (`price_cents`, `compare_at_price_cents`, `min_order_cents`, `value` for `fixed_amount` coupons) are always integer cents (`i64`). Example: `$49.90` = `4990`.

---

## 4. MCP Resources (Live Documentation)

AI clients can read up-to-date repository documentation directly via `resources/read`:

- `oxidstore://docs/storefront-guide` — Full Headless Storefront API guide.
- `oxidstore://docs/ai-mcp-guide` — This AI & MCP administration guide.
