# OxidStore — AI Administration Guide (Native MCP Server)

O **OxidStore** possui um **Servidor MCP (Model Context Protocol)** nativo em `POST /api/v1/mcp` (JSON-RPC 2.0 sobre HTTP), permitindo administrar a loja diretamente pelo **Antigravity**, **Claude Code**, **OpenCode**, **Cursor** ou qualquer cliente compatível com MCP.

---

## 1. Como Gerar um Token MCP
1. Acesse o Painel Admin em `/admin/ai`.
2. Crie um novo token informando um nome (ex.: `Claude Code - MacBook`) e selecionando os escopos desejados:
   - `catalog`: ler e gerenciar produtos, SKUs e coleções
   - `orders`: ver dashboard, listar/consultar pedidos e atualizar status
   - `customers`: listar e consultar clientes
   - `discounts`: listar e criar cupons de desconto
   - `plugins`: listar e ativar/desativar plugins Wasm
3. Copie o token (`oxid_mcp_...`) — ele é exibido apenas uma vez e armazenado como hash SHA-256 no banco.

---

## 2. Como Conectar Seu Agente de IA

### Claude Code (CLI)
```bash
claude mcp add --transport http oxidstore http://localhost:5150/api/v1/mcp \
  --header "Authorization: Bearer SEU_TOKEN_OXID_MCP"
```

### Antigravity / OpenCode / Cursor (`mcp.json`)
```json
{
  "mcpServers": {
    "oxidstore": {
      "url": "http://localhost:5150/api/v1/mcp",
      "headers": {
        "Authorization": "Bearer SEU_TOKEN_OXID_MCP"
      }
    }
  }
}
```

---

## 3. Tools MCP Disponíveis
- **Dashboard & Pedidos (`orders`):** `get_dashboard_stats`, `list_orders`, `get_order`, `update_order_status`
- **Catálogo (`catalog`):** `list_products`, `get_product`, `create_product`, `update_product`, `add_variant`, `update_variant`, `list_collections`, `create_collection`, `list_media`, `attach_product_image`
- **Clientes (`customers`):** `list_customers`, `get_customer`
- **Cupons (`discounts`):** `list_discounts`, `create_discount`
- **Plugins (`plugins`):** `list_plugins`, `toggle_plugin`

## 4. MCP Resources (Documentação Viva)
- `oxidstore://docs/storefront-guide` — Guia completo da API Headless para criar storefronts.
- `oxidstore://docs/ai-mcp-guide` — Este guia de operação via MCP.
