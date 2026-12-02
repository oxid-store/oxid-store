# Documentação do OxidStore

Bem-vindo à central de documentação do **OxidStore**. Todos os guias aqui são mantidos junto ao código-fonte — e os principais também são expostos automaticamente como **MCP Resources** para que agentes de IA possam consultá-los em tempo real.

## Por onde começar?

| Perfil | Guia recomendado | O que você vai aprender |
| :--- | :--- | :--- |
| **Arquitetura & Ops** | [ARCHITECTURE.md](./ARCHITECTURE.md) | Como o binário único funciona, checkout ACID, criptografia de plugins, Docker e atualizações via GitHub Releases. |
| **Dev de Storefront** | [STOREFRONT_GUIDE.md](./STOREFRONT_GUIDE.md) | Como consumir a API Headless (`/api/v1/storefront`), lidar com centavos inteiros (`i64`), carrinho anônimo/autenticado, cupons e checkout. |
| **Autor de Plugins** | [PLUGINS_GUIDE.md](./PLUGINS_GUIDE.md) | Como criar, compilar e empacotar plugins WebAssembly (`.oxid`) para Pagamento, Frete ou Storage (S3/R2/MinIO). |
| **Operação com IA** | [AI_MCP_GUIDE.md](./AI_MCP_GUIDE.md) | Como gerar tokens `oxid_mcp_...` e conectar Antigravity, Claude Code ou OpenCode para administrar a loja pelo terminal. |

## Princípios de Design do Projeto

1. **Zero floats para dinheiro:** Todo valor monetário na API e no banco é um inteiro `i64` em centavos (`12990` = `R$ 129,90`).
2. **Docker-first:** Nenhuma dependência obrigatória na máquina host (Rust, Node e PostgreSQL rodam em containers).
3. **Headless-first com padrão pronto:** O Storefront Vue 3 em `/` é um consumidor de primeira classe da mesma API pública que qualquer frontend externo usa.
4. **Extensibilidade isolada:** Plugins rodam em WebAssembly (**Extism**) com permissões explícitas (`allowed_hosts`) e configurações criptografadas em repouso (**AES-256-GCM**).
5. **AI-Native por padrão:** A documentação e as operações administrativas são acessíveis nativamente via protocolo **MCP**.
