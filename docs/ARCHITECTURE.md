# Arquitetura do OxidStore

O **OxidStore** foi desenhado para entregar simplicidade operacional (um binário + PostgreSQL) sem abrir mão de integridade transacional, segurança de plugins e extensibilidade headless.

## Visão Geral

```mermaid
flowchart LR
  Client["Storefront / Mobile / Browser"] --> Core["OxidStore Core (Rust + Loco.rs)"]
  AdminUI["Admin SPA (/admin)"] --> Core
  AICli["AI CLI (Antigravity / Claude / OpenCode)"] -->|"JSON-RPC 2.0 (POST /api/v1/mcp)"| Core
  Core --> PG[("PostgreSQL 17")]
  Core --> Wasm["Extism Wasm Sandbox (.oxid plugins)"]
  Wasm -->|"allowed_hosts"| External["Gateways / Frete / S3 · R2 · MinIO"]
```

## Pilares Técnicos

### 1. Binário Único com SPAs Embutidas
- O backend em **Rust + Loco.rs 1.4** embute os bundles de produção do **Admin** (`admin/dist` em `/admin`) e do **Storefront** (`storefront/dist` em `/`) via `rust-embed`.
- O container de produção (`docker/Dockerfile`) usa build multi-stage (`admin-builder` + `storefront-builder` + `cargo-chef` + `debian:bookworm-slim`), resultando em uma imagem enxuta e auto-contida.

### 2. Banco de Dados & Integridade Transacional
- **PostgreSQL 17** gerenciado com **SeaORM 2.0** e migrations automáticas (`auto_migrate`).
- **Dinheiro em inteiros (`i64`):** Preços, descontos, frete e totais são armazenados e trafegados em centavos (`price_cents`, `total_cents`) para evitar erros de ponto flutuante.
- **Checkout ACID:**
  - Durante o checkout, as variantes (`product_variants`) e cupons (`discounts`) são travados com `SELECT ... FOR UPDATE` dentro de uma transação.
  - O estoque é reservado (`reserved_quantity`) por uma janela configurável (`reservation_expires_at`).
  - Um worker em background (`ReservationReaperInitializer`, a cada 60s) libera automaticamente reservas de pedidos `pending_payment` expirados.

### 3. Autenticação e Autorização
- **Usuários & Admin:** Senhas com **Argon2id** e tokens **JWT HS512** (chave `JWT_SECRET` em Base64).
- **MCP / Automação:** Tokens dedicados com prefixo `oxid_mcp_...`, armazenados no banco apenas como hash **SHA-256**, com controle granular por escopo (`catalog`, `orders`, `customers`, `discounts`, `plugins`).

### 4. Engine de Plugins WebAssembly (`.oxid`)
- Plugins são pacotes ZIP (`.oxid`) contendo `manifest.json` + `plugin.wasm`.
- Executam em sandbox **Extism** com:
  - Restrição explícita de rede (`allowed_hosts` normalizado sem porta).
  - Configurações sensíveis (chaves de API, secrets S3) criptografadas no PostgreSQL com **AES-256-GCM** usando `PLUGIN_ENCRYPTION_KEY`.
- Interfaces suportadas:
  - `PaymentProvider` (checkout + webhooks em `/api/v1/webhooks/plugins/{slug}`)
  - `ShippingProvider` (cotação de frete)
  - `StorageProvider` (upload/delete de mídia; fallback nativo `local-storage` ou plugin S3/R2/MinIO)

### 5. Atualizações via GitHub Releases
- Em **Configurações (`/admin/settings`)**, o painel consulta a última release (ou pre-release) no GitHub (`GET /api/v1/admin/system/update-check`).
- Opcionalmente, quem usa Docker com o perfil `--profile auto-update` (Watchtower) pode acionar o webhook de atualização (`POST /api/v1/admin/system/update-trigger`) diretamente pela interface.
