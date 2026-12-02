<p align="center">
  <img src="./assets/logo.svg" alt="OxidStore Logo" width="112" height="112" />
</p>

<h1 align="center">OxidStore</h1>

<p align="center">
  <strong>E-commerce open-source, Docker-first, headless-first e nativo para IA — construído em Rust, Loco.rs e WebAssembly.</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-1.85+-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Loco.rs-1.4-DC2626?style=flat-square" alt="Loco.rs" />
  <img src="https://img.shields.io/badge/PostgreSQL-17-336791?style=flat-square&logo=postgresql&logoColor=white" alt="PostgreSQL 17" />
  <img src="https://img.shields.io/badge/Plugins-Extism%20Wasm-654FF0?style=flat-square&logo=webassembly&logoColor=white" alt="Extism Wasm" />
  <img src="https://img.shields.io/badge/AI-Native%20MCP-121415?style=flat-square" alt="MCP Ready" />
  <img src="https://img.shields.io/badge/Docker-First-2496ED?style=flat-square&logo=docker&logoColor=white" alt="Docker First" />
</p>

---

**OxidStore** une a performance e segurança de memória do **Rust** com a produtividade de um framework completo (**Loco.rs + SeaORM**), um painel administrativo e vitrine embutidos em **um único binário**, extensibilidade segura via **plugins WebAssembly (`.oxid`)** e um **servidor MCP nativo** para administrar sua loja diretamente do seu CLI de IA favorito (Antigravity, Claude Code, OpenCode, Cursor).

## Destaques

| Recurso | Descrição |
| :--- | :--- |
| **Binário Único + SPAs Embutidas** | Core Rust entrega a API REST (`/api/v1`), o **Admin** (`/admin`) e o **Storefront** (`/`) embutidos via `rust-embed`. |
| **Administração Nativa via IA (MCP)** | Endpoint `POST /api/v1/mcp` (JSON-RPC 2.0) com tokens por escopo (`oxid_mcp_...`), 20 tools administrativas e docs embutidos. |
| **Plugins Wasm em Sandbox (`.oxid`)** | Estenda pagamentos, frete e storage (S3/R2/MinIO) sem recompilar o core — rodando em sandbox **Extism** com segredos em **AES-256-GCM**. |
| **Checkout ACID & Centavos Inteiros** | Todos os valores monetários em `i64` (centavos) e reserva de estoque com `SELECT ... FOR UPDATE` + reaper automático de pedidos expirados. |
| **Headless-First** | Use o Storefront Vue 3 incluído ou construa o seu próprio em Next.js, Nuxt, Astro, Mobile ou qualquer stack via API REST. |
| **Docker-First** | Zero dependências no host. Suba tudo com `docker compose up` e atualize via GitHub Releases. |

---

## Quick Start (Docker)

Você só precisa de **Docker** e **Docker Compose** instalados.

```bash
# 1. Clone o repositório
git clone https://github.com/satodu/oxid-store.git
cd oxid-store

# 2. Configure as variáveis de ambiente
cp .env.example .env
# Gere um JWT_SECRET em Base64:
# sed -i "s|CHANGE_ME_BASE64|$(openssl rand -base64 32)|" .env

# 3. Suba o ambiente de desenvolvimento (Core + PostgreSQL 17)
docker compose -f docker-compose.dev.yml up -d
```

Crie o primeiro usuário administrador:

```bash
docker exec oxidstore_core_dev cargo loco task create_admin \
  email:admin@oxidstore.local \
  password:AdminPassword123
```

Acesse:
- **Storefront (Loja):** `http://localhost:5150/`
- **Admin (Painel):** `http://localhost:5150/admin`
- **API Health:** `http://localhost:5150/_ping`

### Perfis opcionais no Docker

```bash
# Com storage S3 local (RustFS) para testar o plugin S3 Wasm
docker compose -f docker-compose.dev.yml --profile s3 up -d

# Com cache Valkey (compatível com Redis)
docker compose -f docker-compose.dev.yml --profile cache up -d

# Em produção com auto-update opcional via Watchtower
docker compose --profile auto-update up -d
```

---

## Administração com IA (MCP Nativo)

1. Acesse `/admin/ai` no painel e gere um token `oxid_mcp_...` com os escopos desejados (`catalog`, `orders`, `customers`, `discounts`, `plugins`).
2. Conecte seu cliente MCP em `http://localhost:5150/api/v1/mcp` com `Authorization: Bearer oxid_mcp_...`.
3. Peça diretamente no terminal:
   - *"Liste os produtos em rascunho, melhore a descrição e o SEO de cada um e publique os que têm estoque."*
   - *"Crie um cupom `BEMVINDO10` de 10% com pedido mínimo de R$ 150."*
   - *"Vincule a imagem da galeria ao produto X e atualize a foto da variante preta."*

Veja o guia completo em [docs/AI_MCP_GUIDE.md](./docs/AI_MCP_GUIDE.md).

---

## Documentação

Acesse o portal de documentação completo no [**GitHub Pages (satodu.github.io/oxid-store)**](https://satodu.github.io/oxid-store/) ou navegue pelos arquivos Markdown em [`docs/`](./docs/README.md):

- [**Índice da Documentação**](./docs/README.md) — Mapa completo para lojistas, devs de storefront e autores de plugins.
- [**Arquitetura do Core**](./docs/ARCHITECTURE.md) — Fluxo de dados, banco, transações ACID, segurança e Docker.
- [**Guia de Storefront (Headless API)**](./docs/STOREFRONT_GUIDE.md) — Contratos REST, autenticação, carrinho, checkout e boas práticas.
- [**Guia de Plugins WebAssembly (`.oxid`)**](./docs/PLUGINS_GUIDE.md) — Como criar e empacotar plugins de pagamento, frete e storage.
- [**Guia de Administração via IA (MCP)**](./docs/AI_MCP_GUIDE.md) — Configuração de clientes MCP, escopos, tools e resources.

---

## Estrutura do Repositório

```text
oxid-store/
├── assets/                 # Identidade visual oficial (logo.svg)
├── core/                   # Backend Rust (Loco.rs 1.4 + SeaORM 2.0 + Extism)
│   ├── config/             # Configurações YAML por ambiente
│   ├── migration/          # Migrations SeaORM (PostgreSQL 17)
│   └── src/
│       ├── controllers/    # API Admin, Storefront, Webhooks, MCP e SPAs
│       ├── models/         # Entidades SeaORM
│       ├── plugins/        # Traits e Host WebAssembly (Extism)
│       └── services/       # Regras de negócio (catálogo, checkout, mídia, etc.)
├── admin/                  # Painel Admin SPA (Vue 3 + TS · Oriental Brutalismo)
├── storefront/             # Vitrine SPA padrão (Vue 3 + TS + Tailwind v4)
├── examples/
│   └── plugin-s3-storage/  # Plugin real Wasm S3/R2/MinIO (AWS SigV4)
├── docker/                 # Dockerfiles de produção (multi-stage) e dev
└── docs/                   # Documentação viva (também servida via MCP Resources)
```

---

## Licença

Distribuído sob licença open-source. Contribuições, issues e pull requests são muito bem-vindos.
