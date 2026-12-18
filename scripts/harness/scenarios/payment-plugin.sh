#!/usr/bin/env bash
# Installs the fake payment plugin through the Admin API (the calls the UI makes), places an order,
# pays it with the plugin's webhook, and checks a decline. The installment cases are in installments.sh.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/_init.sh"

PKG="$HARNESS_ROOT/scripts/harness/.build/harness-payment.oxid"
[ -f "$PKG" ] || skip_scenario "harness-payment.oxid not built (run scripts/harness/plugins/build.sh; needs docker)"

remove_all_plugins
api_upload /api/v1/admin/plugins/upload "$PKG"
expect_status "the plugin package installs" 2??
api PATCH /api/v1/admin/plugins/harness-payment/toggle '{"is_active":true}'
expect_status "the plugin turns on" 2??
api_as "" GET /api/v1/storefront/payment-methods
expect_jq "the storefront lists the plugin with pix, boleto and credit_card" 'map(select(.slug=="harness-payment")) | .[0].methods == ["pix","boleto","credit_card"]'

mk_product "Paid $SUF" 9000 10 || exit 2
mk_customer "pay-$SUF@harness.test" || exit 2
mk_cart "$VARIANT_ID" 1 "$CUSTOMER_TOKEN"
api_as "$CUSTOMER_TOKEN" POST /api/v1/storefront/checkout \
  "$(checkout_body "$CART_ID" "pay-$SUF@harness.test" '{"payment_plugin_id":"harness-payment","payment_method":"pix"}')"
expect_status "checkout with the plugin creates the order" 2??
ORDER_ID="$(jqb '.id // empty')"
expect_jq "the order waits for payment" '.status == "pending_payment" or .status == "pending"'
expect_jq "the payload has the payment URL from the plugin" '(.payment_payload | tostring) | contains("harness.invalid/pay/")'
EXT="$(jqb '.payment_external_id // empty')"
[ -n "$EXT" ] || fail "no external id on the order"

api_as "" POST /api/v1/webhooks/plugins/harness-payment "$(jq -nc --arg e "$EXT" '{external_id:$e,status:"approved"}')"
expect_status "the plugin webhook is accepted" 2??
api GET "/api/v1/admin/orders/$ORDER_ID"
expect_jq "the order is paid after the webhook" '.status == "paid"'

# A late cancel notice from the gateway (expired or canceled) must not undo a paid order.
api_as "" POST /api/v1/webhooks/plugins/harness-payment "$(jq -nc --arg e "$EXT" '{external_id:$e,status:"canceled"}')"
api GET "/api/v1/admin/orders/$ORDER_ID"
expect_jq "a late gateway cancel notice leaves the paid order paid" '.status == "paid"'

# A decline never leaves an order marked as paid.
mk_cart "$VARIANT_ID" 1 "$CUSTOMER_TOKEN"
api_as "$CUSTOMER_TOKEN" POST /api/v1/storefront/checkout \
  "$(checkout_body "$CART_ID" "decline-$SUF@harness.test" '{"payment_plugin_id":"harness-payment","payment_method":"credit_card"}')"
if [ "${STATUS:0:1}" = 2 ]; then
  expect_jq "a declined payment never shows as paid" '.status != "paid"'
else
  expect_status "a declined payment is refused with a client/gateway error, not a crash" 4??
fi

# Installments: this package does not declare supports_installments, so the core offers 1x only.
if core_has 'supports_installments'; then
  api_as "" GET "/api/v1/storefront/installments?total_cents=100000"
  expect_jq "no installment beyond 1x while the plugin does not declare support" 'length == 1 and .[0].installments == 1'
else
  skip "installments: the core has no 'supports_installments' manifest field"
fi
remove_all_plugins
finish
