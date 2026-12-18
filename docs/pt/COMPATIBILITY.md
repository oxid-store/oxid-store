# Promessa de compatibilidade

A partir da 1.0.0 a OxidStore segue o [versionamento semântico](https://semver.org/lang/pt-BR/) para aquilo em
que outras pessoas constroem: vitrines, plugins e temas. Em toda versão 1.x, o que está listado aqui como
congelado continua funcionando. Uma coisa congelada só pode mudar na 2.0.

## O que é congelado

| Parte | Congelado na 1.x |
| :--- | :--- |
| **API da loja** (`/api/v1/storefront/*`) | Caminhos, métodos, parâmetros de consulta, os campos de uma requisição, cada chave de uma resposta com o seu tipo e o que cada código de status significa. O dinheiro continua sendo um inteiro em centavos. |
| **Pacotes de plugin** (`.oxid`) | Os arquivos do pacote (`manifest.json`, `plugin.wasm` e o `AGENTS.md` opcional), cada campo do `manifest.json`, os tipos de plugin, as funções que um plugin de cada tipo precisa exportar e as funções que o core oferece ao plugin (`store_get`, `store_set`, `store_delete`, `store_list`, `read_carts`, `read_customer_cart`, `read_orders`, `read_products`). |
| **Temas** | O `theme.json` (`slug`, `name`, `version`, `min_oxidstore_version`, `description`, `pages`), os caminhos que um tema não pode usar (`/account`, `/admin`, `/api`, `/assets`, `/c`, `/cart`, `/checkout`, `/media`, `/orders`, `/p`, `/privacy`, `/terms`) e o envio do `.zip` descrito no [Guia da Storefront](./STOREFRONT_GUIDE.md). |

## O que ainda pode mudar na 1.x

- Um endpoint novo, um campo opcional novo numa requisição, uma chave nova numa resposta.
- Um tipo de plugin novo, uma exportação opcional nova, uma função nova oferecida aos plugins, um campo opcional novo no `manifest.json`.
- Um campo novo no `theme.json`. O core ignora os campos que não conhece, então os seus próprios campos são seguros.

Um cliente deve ignorar as chaves que não conhece. Uma chave de resposta nunca some e nunca muda de tipo
(um valor que pode estar vazio vem como `null`, não ausente).

## O que não é congelado

A API do Admin (`/api/v1/admin/*`), as ferramentas de IA (MCP), o conteúdo dos webhooks de saída e as telas do
Admin podem mudar em qualquer versão. Leia o `CHANGELOG.md` antes de atualizar.

## Remover algo

Nada do que é congelado é removido na 1.x. O que vai sair na 2.0 é anunciado no `CHANGELOG.md` e na documentação
pelo menos uma versão menor antes, e continua funcionando até lá.

## Como é conferido

Antes de toda versão o projeto roda, no pull request da release:

- `scripts/harness/scenarios/contract.sh`: chama os principais endpoints da loja numa loja de verdade (catálogo,
  login, conta, carrinho, checkout, pedidos) e compara cada chave e tipo com
  `scripts/harness/contract/storefront.shapes.json`. Uma chave que some ou muda de tipo falha. Para congelar uma
  chave nova, rode com `CONTRACT_UPDATE=1` e revise a diferença: ela só pode crescer.
- Um teste (`published_plugin_manifests_still_open`) abre os manifestos de todos os plugins publicados até hoje,
  guardados em `core/tests/fixtures/manifests/`, e outro confere os tipos de plugin, as exportações obrigatórias e
  as funções oferecidas aos plugins.
- Um teste (`documented_theme_json_keeps_opening`) abre um `theme.json` que usa todos os campos documentados.
- O teste de atualização (`scripts/upgrade-test.sh`): a versão anterior, com dados, é trocada pelo código novo no
  mesmo banco, e o que a versão antiga mostrava continua lá.
