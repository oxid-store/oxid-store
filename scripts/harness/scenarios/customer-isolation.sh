#!/usr/bin/env bash
# A customer token never opens the Admin API, and one customer never reads another one's order.
# The orders are made with the pix-mock payment, so this scenario needs the core in development
# mode for the order part (HARNESS_ENV=development); in production mode that part is skipped.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/_init.sh"

mk_customer "a-$SUF@harness.test" || exit 2; A_TOKEN="$CUSTOMER_TOKEN"
mk_customer "b-$SUF@harness.test" || exit 2; B_TOKEN="$CUSTOMER_TOKEN"

for path in /api/v1/admin/orders /api/v1/admin/customers /api/v1/admin/settings /api/v1/admin/plugins /api/v1/admin/products; do
  api_as "$A_TOKEN" GET "$path"
  expect_status "customer token gets 401 on $path" 401
done
api_as "$A_TOKEN" GET /api/v1/admin/auth/me
expect_status "customer token gets 401 on /admin/auth/me" 401
api_as "" GET /api/v1/admin/orders
expect_status "no token gets 401 on the admin API" 401

# Orders: need a payment that works without plugins (pix-mock, development mode only).
api_as "" GET /api/v1/storefront/payment-methods
if [ "$(printf '%s' "$BODY" | jq 'length')" = 0 ]; then
  if [ -f "$HARNESS_ROOT/scripts/harness/.build/harness-payment.oxid" ]; then
    install_plugin "$HARNESS_ROOT/scripts/harness/.build/harness-payment.oxid" harness-payment '{"decline_trigger":"decline"}' \
      && PAY_SLUG=harness-payment
  fi
  [ -n "${PAY_SLUG:-}" ] || skip_scenario "order isolation needs a payment method: use HARNESS_ENV=development or build the plugins (plugins/build.sh)"
else
  PAY_SLUG=pix-mock
fi
mk_product "Isolation $SUF" 2500 10 || exit 2
mk_cart "$VARIANT_ID" 1 "$A_TOKEN"
CHECKOUT="$(checkout_body "$CART_ID" "a-$SUF@harness.test" "$(jq -nc --arg p "$PAY_SLUG" '{payment_plugin_id:$p}')")"
if [ "$PAY_SLUG" = harness-payment ]; then CHECKOUT="$(printf '%s' "$CHECKOUT" | jq -c '. + {payment_method:"pix"}')"; fi
api_as "$A_TOKEN" POST /api/v1/storefront/checkout "$CHECKOUT"
expect_status "customer A places an order" 2??
ORDER_ID="$(jqb '.id // empty')"
if [ -n "$ORDER_ID" ]; then
  api_as "$A_TOKEN" GET "/api/v1/storefront/orders/$ORDER_ID"
  expect_status "customer A reads their own order" 200
  api_as "$B_TOKEN" GET "/api/v1/storefront/orders/$ORDER_ID"
  expect_status "customer B cannot read A's order" 401 403 404
  api_as "$B_TOKEN" POST "/api/v1/storefront/orders/$ORDER_ID/cancel"
  expect_status "customer B cannot cancel A's order" 401 403 404
  api_as "" GET "/api/v1/storefront/orders/$ORDER_ID"
  expect_status "no token cannot read A's order" 401 403 404
  api_as "$B_TOKEN" GET /api/v1/storefront/orders
  expect_jq "B's order list does not include A's order" '(.items // .) | map(.id) | index("'"$ORDER_ID"'") == null'
fi
[ "$PAY_SLUG" = harness-payment ] && remove_all_plugins
finish
