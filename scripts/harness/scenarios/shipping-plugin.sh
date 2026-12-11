#!/usr/bin/env bash
# Fake shipping plugin: fixed rates work at checkout, and a plugin that fails must leave the checkout
# usable (PLUGINS_GUIDE "When No Plugin Is Installed", question 5).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/_init.sh"

SHIP="$HARNESS_ROOT/scripts/harness/.build/harness-shipping.oxid"
PAY="$HARNESS_ROOT/scripts/harness/.build/harness-payment.oxid"
[ -f "$SHIP" ] && [ -f "$PAY" ] || skip_scenario "plugins not built (run scripts/harness/plugins/build.sh; needs docker)"

remove_all_plugins
api PUT /api/v1/admin/settings '{"shipping_origin_zip":"01001000"}'
install_plugin "$PAY" harness-payment '{"decline_trigger":"decline"}' || exit 2
install_plugin "$SHIP" harness-shipping '{"mode":"ok"}' || exit 2
mk_product "Shipped $SUF" 8000 10 || exit 2
ITEMS="$(jq -nc '{dest_zip:"20040020",items:[{sku:"X",quantity:1,weight_grams:300}]}')"

api_as "" POST /api/v1/storefront/shipping/rates "$ITEMS"
expect_status "shipping rates answer" 200
expect_jq "the plugin returns its two fixed rates" '.[0].rates | map(.service_code) == ["HARNESS-STD","HARNESS-EXP"]'

mk_cart "$VARIANT_ID" 1 ""
BODYJ="$(checkout_body "$CART_ID" "ship-$SUF@harness.test" '{"payment_plugin_id":"harness-payment","payment_method":"pix","shipping_service_code":"HARNESS-STD","shipping_plugin_slug":"harness-shipping"}')"
api_as "" POST /api/v1/storefront/checkout "$BODYJ"
expect_status "checkout with a chosen rate works" 2??
expect_jq "the order carries the fixed shipping price (1500)" '.shipping_cents == 1500'

api PUT /api/v1/admin/plugins/harness-shipping/config '{"mode":"fallback"}'
api_as "" POST /api/v1/storefront/shipping/rates "$ITEMS"
expect_jq "fallback mode: the plugin answers with its fixed fallback rate" '.[0].rates[0].service_code == "HARNESS-FALLBACK"'

api PUT /api/v1/admin/plugins/harness-shipping/config '{"mode":"fail"}'
api_as "" POST /api/v1/storefront/shipping/rates "$ITEMS"
# Convention 5: a shipping plugin that fails must leave the checkout usable (no rate and a clear
# message), and must not leak the plugin's internal error to the shopper.
expect_status "failing shipping plugin: the rates call still answers (no rate, not an error)" 200
mk_cart "$VARIANT_ID" 1 ""
api_as "" POST /api/v1/storefront/checkout "$(checkout_body "$CART_ID" "ship2-$SUF@harness.test" '{"payment_plugin_id":"harness-payment","payment_method":"pix","shipping_service_code":"HARNESS-STD","shipping_plugin_slug":"harness-shipping"}')"
if [ "${STATUS:0:1}" = 2 ]; then
  pass "failing shipping plugin: checkout still goes through"
elif printf '%s' "$BODY" | grep -qi 'wasm plugin'; then
  fail "failing shipping plugin: checkout is blocked with the plugin's internal error shown to the shopper (HTTP $STATUS): ${BODY:0:200}"
else
  pass "failing shipping plugin: checkout is refused with a clear message (HTTP $STATUS)"
fi
remove_all_plugins
finish
