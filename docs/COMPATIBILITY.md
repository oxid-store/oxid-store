# Compatibility Promise

From 1.0.0 OxidStore follows [semantic versioning](https://semver.org/) for what other people build on:
storefronts, plugins and themes. In every 1.x release, what is listed as frozen here keeps working.
Something frozen can only change in 2.0.

## What Is Frozen

| Part | Frozen in 1.x |
| :--- | :--- |
| **Storefront API** (`/api/v1/storefront/*`) | Paths, methods, query parameters, the fields of a request, every key of a response with its type, and what each status code means. Money stays an integer in cents. |
| **Plugin packages** (`.oxid`) | The files of the package (`manifest.json`, `plugin.wasm`, optional `AGENTS.md`), every field of `manifest.json`, the plugin types, the functions a plugin of each type must export, and the functions the core offers a plugin (`store_get`, `store_set`, `store_delete`, `store_list`, `read_carts`, `read_customer_cart`, `read_orders`, `read_products`). |
| **Themes** | `theme.json` (`slug`, `name`, `version`, `min_oxidstore_version`, `description`, `pages`), the paths a theme may not use (`/account`, `/admin`, `/api`, `/assets`, `/c`, `/cart`, `/checkout`, `/media`, `/orders`, `/p`, `/privacy`, `/terms`), and the `.zip` upload described in the [Storefront Guide](./STOREFRONT_GUIDE.md). |

## What May Still Change in 1.x

- A new endpoint, a new optional field in a request, a new key in a response.
- A new plugin type, a new optional export, a new function offered to plugins, a new optional field in `manifest.json`.
- A new field in `theme.json`. The core ignores fields it does not know, so your own fields are safe.

A client must ignore the keys it does not know. A response key never goes missing and never changes type
(a value that can be empty is `null`, not absent).

## Not Frozen

The Admin API (`/api/v1/admin/*`), the AI (MCP) tools, the contents of outbound webhooks and the Admin
screens may change in any release. Read the `CHANGELOG.md` before you update.

## Removing Something

Nothing frozen is removed in 1.x. What is going away in 2.0 is announced in the `CHANGELOG.md` and in the
documentation at least one minor release before, and it keeps working until then.

## How It Is Checked

Before every release the project runs, on the release pull request:

- `scripts/harness/scenarios/contract.sh`: calls the main storefront endpoints on a real store (catalog,
  sign-in, account, cart, checkout, orders) and compares every key and type with
  `scripts/harness/contract/storefront.shapes.json`. A key that goes missing or changes type fails. To freeze
  a new key, run it with `CONTRACT_UPDATE=1` and review the diff: it must only grow.
- A test (`published_plugin_manifests_still_open`) opens the manifests of every plugin published so far, kept in
  `core/tests/fixtures/manifests/`, and another one checks the plugin types, the required exports and the
  functions offered to plugins.
- A test (`documented_theme_json_keeps_opening`) opens a `theme.json` that uses every documented field.
- The upgrade test (`scripts/upgrade-test.sh`): the previous release, with data, is replaced by the new code on
  the same database, and what the old version showed is still there.
