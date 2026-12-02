---
layout: home

hero:
  name: OxidStore
  text: Rust, Headless & AI-Native E-Commerce
  tagline: Single binary with embedded Admin and Storefront, sandboxed WebAssembly plugins (.oxid), and a native MCP server to run your store from the terminal.
  image:
    src: /logo.svg
    alt: OxidStore Logo
  actions:
    - theme: brand
      text: Explore Architecture
      link: /ARCHITECTURE
    - theme: alt
      text: Storefront API
      link: /STOREFRONT_GUIDE
    - theme: alt
      text: AI & MCP
      link: /AI_MCP_GUIDE

features:
  - title: Single Binary + Docker-First
    details: Rust core (Loco.rs + SeaORM + PostgreSQL 17) serving the REST API, Admin (/admin), and Storefront (/) in a single container with zero host dependencies.
    link: /ARCHITECTURE
  - title: AI-Native Administration (MCP)
    details: Connect Antigravity, Claude Code, or OpenCode directly to POST /api/v1/mcp with scoped API tokens (oxid_mcp_...) to manage catalog, SEO, orders, media, and settings.
    link: /AI_MCP_GUIDE
  - title: WebAssembly Plugins (.oxid)
    details: Extend payments, shipping, and media storage (S3/R2/MinIO) inside an Extism Wasm sandbox with AES-256-GCM encrypted secrets — no core rebuilds required.
    link: /PLUGINS_GUIDE
  - title: Headless-First & Integer Cents
    details: Use the built-in Vue 3 Storefront or build your own in Next.js, Nuxt, Astro, or Mobile. Monetary values are always i64 cents with ACID stock reservation.
    link: /STOREFRONT_GUIDE
---
