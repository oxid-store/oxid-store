#!/usr/bin/env bash
# Card installments (PLUGINS_GUIDE "Card installments"): the options, the rules the core enforces and what
# the payment plugin receives. Five situations, from "no rules" to shipping + scoped coupon + fee.
# The percentages below are placeholders for the test, not a recommendation. Changes the store settings
# and the installed plugins of the throwaway store, and puts them back at the end.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/_init.sh"

core_has 'supports_installments' || skip_scenario "installments are not in this checkout"
PLAIN_PKG="$HARNESS_ROOT/scripts/harness/.build/harness-payment.oxid"
INST_PKG="$HARNESS_ROOT/scripts/harness/.build/harness-payment-installments.oxid"
SHIP_PKG="$HARNESS_ROOT/scripts/harness/.build/harness-shipping.oxid"
[ -f "$PLAIN_PKG" ] && [ -f "$INST_PKG" ] && [ -f "$SHIP_PKG" ] \
  || skip_scenario "plugins not built (run scripts/harness/plugins/build.sh; needs docker)"

RULES='[{"from":1,"to":1,"fee_percent":0},{"from":2,"to":3,"fee_percent":0},{"from":4,"to":6,"fee_percent":5}]'
set_rules() { # RULES_JSON MIN_INSTALLMENT_CENTS MIN_ORDER_CENTS
  api PUT /api/v1/admin/settings "$(jq -nc --argjson r "$1" --argjson a "$2" --argjson b "$3" \
    '{installment_rules:$r,min_installment_cents:$a,min_installments_order_cents:$b}')"
  case "$STATUS" in 2??) ;; *) echo "set_rules: HTTP $STATUS $BODY" >&2; exit 2 ;; esac
}
quote() { api_as "" GET "/api/v1/storefront/installments?total_cents=$1"; }
order_count() { api GET "/api/v1/admin/orders?per_page=1"; jqb '(.total // .meta.total // (.items // .orders // . | length)) | tostring'; }
card_checkout() { # CART_ID EMAIL [EXTRA_JSON]
  api_as "" POST /api/v1/storefront/checkout "$(checkout_body "$1" "$2" \
    "$(jq -nc --arg p "$PLUGIN" --argjson x "${3:-{\}}" '{payment_plugin_id:$p,payment_method:"credit_card"} + $x')")"
}

# =========================================================================================
echo "# (a) no rules set: only 1x"
remove_all_plugins
set_rules '[]' 500 0
quote 100000
expect_status "quote answers" 200
expect_jq "no rules: only the 1x option" 'length == 1 and .[0].installments == 1 and .[0].fee_cents == 0 and .[0].total_cents == 100000'

# =========================================================================================
echo "# (b) rules set, NO payment plugin"
set_rules "$RULES" 500 0
quote 100000
expect_jq "no payment plugin: only 1x, whatever the rules say" 'length == 1 and .[0].installments == 1'
mk_product "Inst B $SUF" 10000 50 || exit 2; VB="$VARIANT_ID"
mk_cart "$VB" 1 ""
PLUGIN=none card_checkout "$CART_ID" "b-$SUF@harness.test" '{"installments":3}'
expect_status "checkout with installments=3 and no payment plugin is refused with 400" 400

# =========================================================================================
echo "# (c) rules set, fake plugin WITHOUT supports_installments"
install_plugin "$PLAIN_PKG" harness-payment '{"decline_trigger":"decline"}' || exit 2
api_as "" GET /api/v1/storefront/payment-methods
expect_jq "the plain plugin does not declare supports_installments" 'map(select(.slug=="harness-payment")) | .[0].supports_installments == false'
quote 100000
expect_jq "plugin without the flag: only 1x" 'length == 1 and .[0].installments == 1'
BEFORE="$(order_count)"
mk_cart "$VB" 1 ""
PLUGIN=harness-payment card_checkout "$CART_ID" "c-$SUF@harness.test" '{"installments":3}'
expect_status "installments=3 is refused with 400" 400
expect_jq "the refusal names the plugin limit" '(.description // .message // .error // "" | tostring | test("support"; "i"))'
[ "$(order_count)" = "$BEFORE" ] && pass "the refused checkout created no order" || fail "the refused checkout created an order ($BEFORE -> $(order_count))"
PLUGIN=harness-payment card_checkout "$CART_ID" "c1-$SUF@harness.test" '{"installments":1}'
expect_status "installments=1 still works" 2??
expect_jq "no fee stored: installments 1, fee 0, total 10000" '.installments == 1 and .installment_fee_cents == 0 and .total_cents == 10000'
expect_jq "the plugin was asked for one payment and no fee" '(.payment_payload | if type=="string" then fromjson else . end) as $p | $p.installments == 1 and $p.installment_fee_cents == 0'

# =========================================================================================
echo "# (d) rules set, fake plugin WITH supports_installments"
remove_all_plugins
install_plugin "$INST_PKG" harness-payment-installments '{"decline_trigger":"decline"}' || exit 2
PLUGIN=harness-payment-installments
api_as "" GET /api/v1/storefront/payment-methods
expect_jq "the plugin declares supports_installments" 'map(select(.slug=="harness-payment-installments")) | .[0].supports_installments == true'

quote 10000
expect_jq "10000: options 1x to 6x" '[.[].installments] == [1,2,3,4,5,6]'
expect_jq "1x, 2x, 3x have no fee; 3x is 3333 + 3333 + 3334" '.[0].fee_cents == 0 and .[1].fee_cents == 0 and .[2].fee_cents == 0 and .[2].installment_cents == 3333 and .[2].last_installment_cents == 3334 and .[2].total_cents == 10000'
expect_jq "4x: 5% fee (500), total 10500, 2625 each" '.[3].fee_percent == 5 and .[3].fee_cents == 500 and .[3].total_cents == 10500 and .[3].installment_cents == 2625 and .[3].last_installment_cents == 2625'
quote 10001
expect_jq "10001: the fee rounds to the nearest cent (500), 6x is 1750 x5 + 1751" '.[5].fee_cents == 500 and .[5].total_cents == 10501 and .[5].installment_cents == 1750 and .[5].last_installment_cents == 1751'
expect_jq "the parts always add up to the total" 'all(.[]; .installment_cents * (.installments - 1) + .last_installment_cents == .total_cents)'

set_rules "$RULES" 2000 0
quote 10000
expect_jq "minimum installment 2000: 6x (1750) is dropped, 5x (2100) stays" '[.[].installments] == [1,2,3,4,5]'
set_rules "$RULES" 500 20000
quote 19999
expect_jq "minimum order 20000: 19999 only has 1x" 'length == 1'
quote 20000
expect_jq "minimum order 20000: 20000 has installments" 'length > 1'
set_rules "$RULES" 500 0

mk_product "Inst D $SUF" 12000 50 || exit 2; VD="$VARIANT_ID"
mk_customer "d-$SUF@harness.test" || exit 2
mk_cart "$VD" 1 "$CUSTOMER_TOKEN"
CART_D="$CART_ID"
api_as "$CUSTOMER_TOKEN" POST /api/v1/storefront/checkout "$(checkout_body "$CART_D" "d-$SUF@harness.test" \
  '{"payment_plugin_id":"harness-payment-installments","payment_method":"credit_card","installments":7}')"
expect_status "7x is not an option: refused with 400" 400
api_as "$CUSTOMER_TOKEN" POST /api/v1/storefront/checkout "$(checkout_body "$CART_D" "d-$SUF@harness.test" \
  '{"payment_plugin_id":"harness-payment-installments","payment_method":"credit_card","installments":5}')"
expect_status "5x is accepted" 2??
OID="$(jqb '.id // empty')"
expect_jq "the order has installments 5 and a fee of 5% of 12000 (600)" '.installments == 5 and .installment_fee_cents == 600'
expect_jq "total_cents includes the fee: 12000 + 600" '.total_cents == 12600'
expect_jq "the plugin received the same numbers (5x, fee 600, amount 12600)" '(.payment_payload | if type=="string" then fromjson else . end) as $p | $p.installments_received == true and $p.installments == 5 and $p.installment_fee_cents == 600 and $p.amount_cents == 12600'
api GET "/api/v1/admin/orders/$OID"
expect_jq "the Admin shows the same order numbers" '.installments == 5 and .installment_fee_cents == 600 and .total_cents == 12600'

for METHOD in pix boleto; do
  mk_cart "$VD" 1 "$CUSTOMER_TOKEN"
  api_as "$CUSTOMER_TOKEN" POST /api/v1/storefront/checkout "$(checkout_body "$CART_ID" "d-$SUF@harness.test" \
    "$(jq -nc --arg m "$METHOD" '{payment_plugin_id:"harness-payment-installments",payment_method:$m,installments:5}')")"
  if [ "${STATUS:0:1}" = 2 ]; then
    expect_jq "$METHOD ignores the installments number (1x, no fee, total 12000)" '.installments == 1 and .installment_fee_cents == 0 and .total_cents == 12000'
    expect_jq "$METHOD: the plugin was not asked for a split" '(.payment_payload | if type=="string" then fromjson else . end) as $p | $p.installments == 1 and $p.installment_fee_cents == 0'
  else
    fail "$METHOD with an installments number: HTTP $STATUS ${BODY:0:200} (expected it to be ignored)"
  fi
done

# The order page asks for the options of an order that already exists.
api_as "$CUSTOMER_TOKEN" GET "/api/v1/storefront/orders/$OID/installments"
expect_status "the options of an order answer" 200

# =========================================================================================
echo "# (e) scoped coupon, then shipping, then the fee on the final total"
install_plugin "$SHIP_PKG" harness-shipping '{"mode":"ok"}' || exit 2
api PUT /api/v1/admin/settings '{"shipping_origin_zip":"01001000"}'
# The seed coupon "Tag 20%" (see seed.sh) is scoped to a tag. Without a seeded store, make the same one.
api GET "/api/v1/admin/discounts?per_page=200"
TAG="$(printf '%s' "$BODY" | jq -r '[(if type=="array" then . else (.items // .discounts // []) end)[]? | select(.name=="Tag 20%" and .scope[0].kind=="tag")][0].scope[0].target // empty' 2>/dev/null)"
CODE="$(printf '%s' "$BODY" | jq -r '[(if type=="array" then . else (.items // .discounts // []) end)[]? | select(.name=="Tag 20%" and .scope[0].kind=="tag")][0].code // empty' 2>/dev/null)"
if [ -z "$CODE" ]; then
  TAG="inst-$SUF"; CODE="INST$(echo "$SUF" | tr a-z A-Z)"
  api POST /api/v1/admin/discounts "$(jq -nc --arg c "$CODE" --arg t "$TAG" '{code:$c,name:"Tag 20%",discount_type:"percentage",value:20,scope:[{kind:"tag",target:$t}]}')"
  echo "(no seeded 'Tag 20%' coupon: created $CODE)"
fi
mk_product "Inst E tagged $SUF" 10000 50 "$(jq -nc --arg t "$TAG" '{tags:[$t]}')" || exit 2; V1="$VARIANT_ID"
mk_product "Inst E plain $SUF" 5000 50 || exit 2; V2="$VARIANT_ID"
mk_cart "$V1" 1 ""; CART_E="$CART_ID"
api_as "" POST "/api/v1/storefront/carts/$CART_E/items" "$(jq -nc --arg v "$V2" '{variant_id:$v,quantity:1}')"
api_as "" POST "/api/v1/storefront/carts/$CART_E/coupon" "$(jq -nc --arg c "$CODE" '{code:$c}')"
expect_status "the scoped coupon applies" 2??
api_as "" GET "/api/v1/storefront/carts/$CART_E"
expect_jq "discount is 20% of the tagged line only (2000)" '.discount_cents == 2000'
# 15000 - 2000 (coupon) + 1500 (shipping) = 14500; 4x is 5% of that final total = 725 (not 5% of 15000 or 13000).
api_as "" POST /api/v1/storefront/checkout "$(checkout_body "$CART_E" "e-$SUF@harness.test" \
  '{"payment_plugin_id":"harness-payment-installments","payment_method":"credit_card","installments":4,"shipping_service_code":"HARNESS-STD","shipping_plugin_slug":"harness-shipping"}')"
expect_status "checkout with coupon, shipping and 4x" 2??
expect_jq "discount 2000, shipping 1500" '.discount_cents == 2000 and .shipping_cents == 1500'
expect_jq "the fee is 5% of the final total 14500 (725)" '.installments == 4 and .installment_fee_cents == 725'
expect_jq "total_cents = 15000 - 2000 + 1500 + 725 = 15225" '.total_cents == 15225'
expect_jq "the plugin received amount 15225, fee 725, 4x" '(.payment_payload | if type=="string" then fromjson else . end) as $p | $p.amount_cents == 15225 and $p.installment_fee_cents == 725 and $p.installments == 4'

remove_all_plugins
set_rules '[]' 500 0
finish
