# OxidStore Documentation

Welcome to the **OxidStore** documentation hub. Every guide lives alongside the source code — and the core API & AI guides are also served automatically as **MCP Resources** so AI agents can read them in real time.

## Choose Your Journey

| # | Journey | Guide | Who This Is For |
| :--- | :--- | :--- | :--- |
| **01** | **Store Owner** | [Production Deploy Guide](./DEPLOY_GUIDE.md) | Running OxidStore in production on a VPS, Coolify, or Portainer using the pre-built Docker image — zero compilation. |
| **01** | **Store Owner** | [Store Owner Guide](./OWNER_GUIDE.md) | Using the Admin: catalog, orders, returns, privacy, team and AI. |
| **02** | **Storefront Developer** | [Storefront Guide (Headless API)](./STOREFRONT_GUIDE.md) | Building a custom brand storefront in Next.js, Nuxt, Vue, Astro, or Mobile on top of `/api/v1/storefront/*`. |
| **03** | **Plugin Author** | [WebAssembly Plugins Guide](./PLUGINS_GUIDE.md) | Creating sandboxed `.oxid` plugins for payment gateways, shipping rates, address lookup, or S3/R2/MinIO storage. |
| **04** | **Core Contributor** | [Core Contributor Guide](./CONTRIBUTING_GUIDE.md) | Hacking on OxidStore itself (Rust/Loco.rs backend, SeaORM migrations, Vue 3 Admin, embedded Storefront). |

## Core References

- [**HTTP API Reference**](./API.md) — The OpenAPI description served by every store.
- [**Compatibility Promise**](./COMPATIBILITY.md) — What is frozen in 1.x for storefronts, plugins and themes, and how it is checked.
- [**Roadmap**](./ROADMAP.md) — Planned work: foundations, SEO and GEO, privacy, after-sales and integration plugins.
- [**Core Architecture**](./ARCHITECTURE.md) — Single-binary design, ACID checkout, stock reservation reaper, AES-256-GCM plugin secrets, and GitHub Releases updater.
- [**Security & Hardening Guide**](./SECURITY.md) — Storefront `.zip` protections, Wasm sandbox limits, webhook verification, MCP token security, and production checklist.
- [**AI Administration (Native MCP)**](./AI_MCP_GUIDE.md) — Generating scoped `oxid_mcp_...` tokens and managing your store from Antigravity, Claude Code, or OpenCode.
- [**Domain Events & Outbound Webhooks**](./WEBHOOKS_GUIDE.md) — Transactional event outbox, payload examples, HMAC-SHA256 signature verification, retries, and SSRF protection.

## Core Design Principles

1. **Zero floats for money:** Every monetary field in the API and database is an integer `i64` in cents (`12990` = `$129.90`).
2. **Docker-first:** Zero required host dependencies — Rust, Node, and PostgreSQL all run in containers.
3. **Headless-first with a built-in default:** The embedded Vue 3 Storefront at `/` consumes the exact same public API available to any external frontend.
4. **Sandboxed extensibility:** Plugins execute inside **Extism** WebAssembly sandboxes with explicit network allowlists (`allowed_hosts`) and **AES-256-GCM** encrypted configs at rest.
5. **AI-native by default:** Store documentation and administration tools are first-class citizens exposed via **MCP**.
