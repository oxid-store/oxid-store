# OxidStore Documentation

Welcome to the **OxidStore** documentation hub. Every guide lives alongside the source code — and the core guides are also served automatically as **MCP Resources** so AI agents can read them in real time.

## Where to Start

| Audience | Recommended Guide | What You Will Learn |
| :--- | :--- | :--- |
| **Architecture & Ops** | [ARCHITECTURE.md](./ARCHITECTURE.md) | Single-binary design, ACID checkout, plugin encryption, Docker profiles, and GitHub Releases updates. |
| **Storefront Developers** | [STOREFRONT_GUIDE.md](./STOREFRONT_GUIDE.md) | Consuming the Headless API (`/api/v1/storefront`), store settings, integer cents (`i64`), carts, coupons, and checkout. |
| **Plugin Authors** | [PLUGINS_GUIDE.md](./PLUGINS_GUIDE.md) | Building, compiling, and packaging WebAssembly plugins (`.oxid`) for Payments, Shipping, or Storage (S3/R2/MinIO). |
| **AI Operators** | [AI_MCP_GUIDE.md](./AI_MCP_GUIDE.md) | Creating `oxid_mcp_...` tokens and connecting Antigravity, Claude Code, or OpenCode to administer your store. |

## Core Design Principles

1. **Zero floats for money:** Every monetary field in the API and database is an integer `i64` in cents (`12990` = `$129.90` / `R$ 129,90`).
2. **Docker-first:** Zero required host dependencies — Rust, Node, and PostgreSQL all run in containers.
3. **Headless-first with a built-in default:** The embedded Vue 3 Storefront at `/` consumes the exact same public API available to any external frontend.
4. **Sandboxed extensibility:** Plugins execute inside **Extism** WebAssembly sandboxes with explicit network allowlists (`allowed_hosts`) and **AES-256-GCM** encrypted configs at rest.
5. **AI-native by default:** Store documentation and administration tools are first-class citizens exposed via **MCP**.
