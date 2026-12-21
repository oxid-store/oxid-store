#!/usr/bin/env bash
# Affiliate pricing across the four plugin-dependent states: no plugin installed,
# plugin installed but disabled, active plugin without the capability flag, active
# plugin with the capability flag. In every state the priced variants stay visible
# and read-only, and no affiliate line can enter a cart or checkout.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/_init.sh"

core_has "affiliate_url" || skip_scenario "this checkout has no per-variant affiliate links"
core_has "StorefrontVariantDto" || skip_scenario "this checkout has no storefront variants"

affiliate_url='https://marketplace.example/item/99?ref=shop%2F99&campaign=autumn'
variant_url='https://marketplace.example/item/99/red?ref=shop%2F99'
listing="$(jq -nc --arg title "Priced Affiliate $SUF" --arg url "$affiliate_url" \
  '{title:$title, description:"A priced marketplace listing", status:"active", product_type:"affiliate", affiliate_url:$url}')"
api POST /api/v1/admin/products "$listing"
expect_status "create a priced affiliate listing" 2??
priced_id="$(jqb '.id // empty')"
priced_slug="$(jqb '.slug // empty')"

api POST "/api/v1/admin/products/$priced_id/variants" "$(jq -nc --arg url "$variant_url" \
  '{sku:"PRICED-A",title:"Red",price_cents:1990,affiliate_url:$url}')"
expect_status "a variant carries its own marketplace link" 2??
variant_a="$(jqb '.id // empty')"
api POST "/api/v1/admin/products/$priced_id/variants" '{"sku":"PRICED-B","title":"Blue","price_cents":2490}'
expect_status "a variant without a link is accepted" 2??
variant_b="$(jqb '.id // empty')"
api PUT "/api/v1/admin/products/$priced_id/variants/$variant_b" '{"price_cents":2290}'
expect_status "the agenda path can refresh a variant price" 200

check_pricing_state() {
  local state="$1"
  api_as "" GET "/api/v1/storefront/products/$priced_slug"
  expect_status "$state: priced variants stay visible" 200
  expect_jq "$state: each variant shows its price and resolves its link" \
    "(.variants | length == 2) and .variants[0].price_cents == 1990 and .variants[0].affiliate_url == \"$variant_url\" and .variants[1].price_cents == 2290 and .variants[1].affiliate_url == \"$affiliate_url\" and ([.variants[] | has(\"cost_cents\")] | any | not) and ([.variants[] | has(\"external_id\")] | any | not)"
  mk_cart "$variant_a" 1 || { fail "$state: could not create a cart"; finish; }
  expect_status "$state: an affiliate line cannot enter a cart" 400
  affiliate_quote="$(jq -nc '{dest_zip:"20040020",items:[{sku:"PRICED-A",quantity:1,weight_grams:100}]}')"
  api_as "" POST /api/v1/storefront/shipping/rates "$affiliate_quote"
  expect_status "$state: affiliate-only quote answers" 200
  expect_jq "$state: affiliate-only quote has no rates" '. == []'
  api_as "" POST /api/v1/storefront/checkout "$(checkout_body "$CART_ID" "pricing-$SUF@harness.test")"
  expect_status "$state: an empty cart cannot check out" 400
}

remove_all_plugins
check_pricing_state "no plugin"
shipping_dir="$HARNESS_ROOT/scripts/harness/.build"
if [ -f "$shipping_dir/harness-shipping.oxid" ] &&
   [ -f "$shipping_dir/harness-payment.oxid" ] &&
   [ -f "$shipping_dir/harness-payment-installments.oxid" ]; then
  api_upload /api/v1/admin/plugins/upload "$shipping_dir/harness-shipping.oxid"
  expect_status "install the disabled shipping plugin" 2??
  check_pricing_state "plugin disabled"

  api PUT /api/v1/admin/plugins/harness-shipping/config '{"mode":"weight"}'
  expect_status "configure the shipping test plugin by weight" 200
  api PATCH /api/v1/admin/plugins/harness-shipping/toggle '{"is_active":true}'
  expect_status "enable the shipping plugin" 200
  install_plugin "$shipping_dir/harness-payment.oxid" harness-payment '{}' || exit 2
  check_pricing_state "active plugin without capability flag"

  api PATCH /api/v1/admin/plugins/harness-payment/toggle '{"is_active":false}'
  expect_status "disable the payment plugin without the capability flag" 200
  install_plugin "$shipping_dir/harness-payment-installments.oxid" harness-payment-installments '{}' || exit 2
  check_pricing_state "active plugin with capability flag"
else
  skip "remaining states require the shipping and payment fixtures (run scripts/harness/plugins/build.sh)"
fi
remove_all_plugins
finish
