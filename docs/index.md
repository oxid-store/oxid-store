---
layout: home

hero:
  name: OxidStore
  text: Rust, Headless & AI-Native E-Commerce
  tagline: Single binary with embedded Admin and Storefront, sandboxed WebAssembly plugins (.oxid), and a native MCP server — built to deploy in minutes and scale cleanly.
  image:
    src: /logo.svg
    alt: OxidStore Logo
  actions:
    - theme: brand
      text: Deploy in Production
      link: /DEPLOY_GUIDE
    - theme: alt
      text: Storefront API
      link: /STOREFRONT_GUIDE
    - theme: alt
      text: Contribute to Core
      link: /CONTRIBUTING_GUIDE

features:
  - title: 01 · Store Owner (Production Deploy)
    details: Run OxidStore on any VPS, Coolify, or Portainer with a single docker-compose.yml pulling the pre-built GHCR image — zero Rust compilation, automatic HTTPS, and optional 1-click updates.
    link: /DEPLOY_GUIDE
    linkText: Read Deploy Guide →
  - title: 02 · Storefront Developer (Headless)
    details: Spin up the OxidStore API locally in seconds via Docker and build a custom storefront in Next.js, Nuxt, Vue, Astro, or Mobile — with integer cents, ACID checkout, and AI-readable docs.
    link: /STOREFRONT_GUIDE
    linkText: Read Storefront Guide →
  - title: 03 · Plugin Author (Wasm .oxid)
    details: Build sandboxed payment gateways, shipping calculators, address lookups, or S3/R2/MinIO storage drivers in Rust, Go, or TypeScript using Extism — packaged as .oxid ZIPs with AES-256-GCM encrypted secrets.
    link: /PLUGINS_GUIDE
    linkText: Read Plugins Guide →
  - title: 04 · Core Contributor (System Dev)
    details: Clone the monorepo and develop the Rust/Loco.rs backend, SeaORM migrations, Vue 3 Admin, and embedded Storefront with hot-reload inside Docker — zero host toolchain required.
    link: /CONTRIBUTING_GUIDE
    linkText: Read Contributor Guide →
---
