---
layout: home

hero:
  name: OxidStore
  text: E-commerce Rust, Headless & AI-Native
  tagline: Binário único com Admin e Storefront embutidos, plugins WebAssembly em sandbox (.oxid) e servidor MCP nativo para administrar sua loja pelo terminal.
  image:
    src: /logo.svg
    alt: OxidStore Logo
  actions:
    - theme: brand
      text: Começar pela Arquitetura
      link: /ARCHITECTURE
    - theme: alt
      text: Guia de Storefront
      link: /STOREFRONT_GUIDE
    - theme: alt
      text: IA & MCP
      link: /AI_MCP_GUIDE

features:
  - title: Binário Único + Docker-First
    details: Core Rust (Loco.rs + SeaORM + PostgreSQL 17) entregando API REST, Admin (/admin) e Storefront (/) em um único container sem dependências no host.
    link: /ARCHITECTURE
  - title: Administração Nativa via IA (MCP)
    details: Conecte Antigravity, Claude Code ou OpenCode direto em POST /api/v1/mcp com tokens por escopo (oxid_mcp_...) para gerenciar catálogo, SEO, pedidos e mídia.
    link: /AI_MCP_GUIDE
  - title: Plugins WebAssembly (.oxid)
    details: Estenda pagamentos, frete e storage (S3/R2/MinIO) em sandbox Extism com segredos criptografados em AES-256-GCM — sem recompilar o core.
    link: /PLUGINS_GUIDE
  - title: Headless-First & Centavos Inteiros
    details: Use o Storefront Vue 3 incluído ou crie o seu em Next.js, Nuxt, Astro ou Mobile. Valores sempre em i64 (centavos) e checkout ACID com reserva de estoque.
    link: /STOREFRONT_GUIDE
---
