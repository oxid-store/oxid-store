# Ecosystem

OxidStore is one core plus repositories around it. All live under the `oxid-store` organization on
GitHub. This page says what each one is for and how they connect.

| Repository | Visibility | What it is |
| :--- | :--- | :--- |
| `oxid-store` | public | The core: Rust API, Wasm plugin host, MCP server, Admin, and the reference storefront embedded in the binary. Released as the image `ghcr.io/oxid-store/oxid-store`. |
| `oxid-store-front-sample` | public | The reference theme: a standalone Vue storefront that talks to the core over HTTP. Its `AGENTS.md` lists the core features every theme must follow. |
| `oxid-store-plugin-asaas` | public | Payment plugin (Pix, boleto, card, installments). Released as `asaas.oxid`. |
| `oxid-store-plugin-s3-storage` | public | Storage plugin: media and product files in S3, Cloudflare R2, Hetzner Object Storage, DigitalOcean Spaces or MinIO. Released as `s3-storage.oxid`. |
| `oxid-store-plugin-mercadopago` | public | Payment plugin (Pix, boleto, card in Mercado Pago's own secure fields). Beta, tested on a test account. Released as `mercadopago.oxid`; needs OxidStore 0.0.19-beta. |
| `oxid-store-plugin-affiliate-shopee` | public | Integration plugin: creates and updates the prices of Shopee affiliate products. Released as `affiliate-shopee.oxid`; creating the variant from the link needs OxidStore 0.0.26-beta. |
| `oxid-store-plugin-superfrete` | private for now | Shipping plugin (quotes). Released as `superfrete.oxid`. |
| `oxid-cloud` | private | Control plane to manage several OxidStore instances. Only a README so far. |
| `oxid-store-site` | private | The institutional site. Only a README so far. |

## How they connect

- A theme or any front end reads and writes the core only through `/api/v1/storefront/*`
  (documented by the core's OpenAPI and in [STOREFRONT_GUIDE.md](./STOREFRONT_GUIDE.md)).
- A plugin is a Wasm file the owner installs in the Admin. It declares what it does in its manifest
  (type, capabilities such as `supports_installments`); the core decides what to offer from that.
  See [PLUGINS_GUIDE.md](./PLUGINS_GUIDE.md).
- Owners and AI assistants manage a store through the MCP server
  ([AI_MCP_GUIDE.md](./AI_MCP_GUIDE.md)); the Admin uses the same services.
- A change that touches a contract (API field, setting, manifest flag) usually needs a pull request in
  the core first, then in the theme and plugins. Merge the core, release it, then release the others
  so nothing depends on a version that is not published.

## Where to test what

- Core behaviour: the harness in `scripts/harness/` (fake payment and shipping plugins, scenarios).
- A theme: run it against a dev core; its README explains the environment.
- A real plugin against its provider: provider sandbox, with keys pasted in the Admin only.
