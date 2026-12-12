#!/usr/bin/env bash
# A store with NO plugin (CONTRIBUTING_GUIDE convention 7, PLUGINS_GUIDE "When No Plugin Is Installed").
# Removes every plugin of the throwaway store first.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/_init.sh"

remove_all_plugins
api GET /api/v1/admin/plugins
expect_jq "the plugin list is empty" '(if type=="array" then . else (.items // .plugins // []) end) | length == 0'

# 1. Payment methods: nothing to pick, no crash.
api_as "" GET /api/v1/storefront/payment-methods
expect_status "payment methods answers" 200
if [ "${ENV_NAME:-production}" = production ]; then
  expect_jq "payment methods is an empty list (no plugin, no mock in production)" 'type=="array" and length==0'
else
  expect_jq "payment methods lists only the built-in mock (development mode)" 'type=="array" and all(.[]; .is_native==true)'
fi

# 2. Price on request: the product shows its price-request state, no price leaks.
api PUT /api/v1/admin/settings '{"price_request_url":"https://wa.me/5511999990000"}'
api PUT /api/v1/admin/settings '{"price_request_url":"javascript:alert(1)"}'
expect_status "a javascript: price request link is refused" 400
mk_product "On request $SUF" 123456 5 '{"price_on_request":true}' || fail "could not create the price-on-request product"
api_as "" GET "/api/v1/storefront/products/$PRODUCT_SLUG"
expect_status "price-on-request product is public" 200
expect_jq "product is flagged price_on_request" '.price_on_request == true'
expect_jq "its price is hidden (0)" '.variants | all(.[]; .price_cents == 0)'
api_as "" GET /api/v1/storefront/settings
expect_jq "the storefront settings carry the price request link" '.price_request_url == "https://wa.me/5511999990000"'

# 3. A normal product can still go to the cart.
mk_product "Normal $SUF" 4200 10 || fail "could not create the normal product"
NORMAL_VARIANT="$VARIANT_ID"
mk_cart "$NORMAL_VARIANT" 2 ""
expect_status "adding a normal product to the cart works" 2??
api_as "" GET "/api/v1/storefront/carts/$CART_ID"
expect_jq "cart total is 2 x 4200" '.subtotal_cents == 8400'

# 4. Checkout is refused with a clear error, not a crash (production mode: no pix-mock either).
if [ "${ENV_NAME:-production}" != production ]; then
  skip "checkout refusal: development mode has the built-in pix-mock (use the default HARNESS_ENV=production)"
else
  api_as "" POST /api/v1/storefront/checkout "$(checkout_body "$CART_ID" "buyer-$SUF@harness.test")"
  expect_status "checkout with no payment plugin is refused (4xx, not 5xx)" 4??
  expect_jq "the refusal has a message" '(.description // .message // .error // "" | tostring | length) > 0'
  api_as "" GET "/api/v1/storefront/carts/$CART_ID"
  expect_jq "the cart is still intact after the refused checkout" '.items_count == 2'
fi

# 5. Installments: only 1x without a plugin. Skipped when this checkout has no installments yet.
if core_has '"/installments"'; then
  api_as "" GET "/api/v1/storefront/installments?total_cents=100000"
  expect_status "installment options answer" 200
  expect_jq "only one option (1x) with no payment plugin" 'length == 1 and .[0].installments == 1'
else
  skip "installments: not in this checkout yet (open PR #84, feat/card-installments)"
fi
finish
