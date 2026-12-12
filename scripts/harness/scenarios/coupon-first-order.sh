#!/usr/bin/env bash
# First-purchase coupons, the per-customer limit, and coupon dates through the MCP.
# Needs a payment method (HARNESS_ENV=development gives the built-in pix-mock); skips without one.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/_init.sh"

core_has 'first_order_only' || skip_scenario "first-purchase coupons are not in this checkout"
api_as "" GET /api/v1/storefront/payment-methods
printf '%s' "$BODY" | grep -q 'pix-mock' || skip_scenario "no payment method: start the harness with HARNESS_ENV=development"

UP="$(echo "$SUF" | tr a-z A-Z)"
mk_product "Coupon item $SUF" 10000 200 || exit 2; VARIANT="$VARIANT_ID"

# mk_coupon CODE JSON_EXTRA: percentage 10 coupon plus the extra fields.
mk_coupon() {
  api POST /api/v1/admin/discounts "$(jq -nc --arg c "$1" --argjson x "${2:-{\}}" \
    '{code:$c,name:$c,discount_type:"percentage",value:10} + $x')"
}

# buy CODE EMAIL [TOKEN]: one checkout with the coupon. Sets STATUS/BODY and ORDER_ID. Retries on 429.
buy() {
  local code="$1" email="$2" token="${3:-}" try
  mk_cart "$VARIANT" 1 "$token" || return 1
  for try in 1 2 3 4; do
    api_as "$token" POST /api/v1/storefront/checkout \
      "$(checkout_body "$CART_ID" "$email" "$(jq -nc --arg c "$code" '{coupon_code:$c}')")"
    [ "$STATUS" = 429 ] || break
    sleep 15
  done
  ORDER_ID="$(jqb '.id // empty')"
}

set_status() { api PATCH "/api/v1/admin/orders/$1/status" "$(jq -nc --arg s "$2" '{status:$s}')"; }

WELCOME="WELCOME$UP"; TWICE="TWICE$UP"; OLD="OLD$UP"
mk_coupon "$WELCOME" '{"first_order_only":true}'
expect_status "first-purchase coupon is created" 2??
expect_jq "the coupon shows first_order_only" '.first_order_only == true and .max_uses_per_customer == null'
mk_coupon "$TWICE" '{"max_uses_per_customer":2}'
expect_status "per-customer coupon is created" 2??
mk_coupon "$OLD"
expect_jq "an old-style coupon has no buyer rules" '.first_order_only == false and .max_uses_per_customer == null'
mk_coupon "BAD$UP" '{"max_uses_per_customer":0}'
expect_status "a per-customer limit of 0 is refused" 4??

# --- first purchase, signed-in customer ---------------------------------------------------------
mk_customer "first-$SUF@harness.test" || exit 2; A_TOKEN="$CUSTOMER_TOKEN"
buy "$WELCOME" "first-$SUF@harness.test" "$A_TOKEN"
expect_status "a new customer can use the welcome coupon" 2??
expect_jq "the order has the 10% discount" '.discount_cents == 1000'
A1="$ORDER_ID"
buy "$WELCOME" "first-$SUF@harness.test" "$A_TOKEN"
expect_status "a second order while the first waits payment is refused (the use is held)" 4??
set_status "$A1" paid
expect_status "the first order is marked paid" 2??
buy "$WELCOME" "first-$SUF@harness.test" "$A_TOKEN"
expect_status "after a paid order the coupon is refused" 4??
expect_jq "the message says it is for a first purchase" '(tostring | test("first purchase"))'

# The cart endpoint checks a signed-in customer against their own history.
mk_cart "$VARIANT" 1 "$A_TOKEN"
api_as "$A_TOKEN" POST "/api/v1/storefront/carts/$CART_ID/coupon" "$(jq -nc --arg c "$WELCOME" '{code:$c}')"
expect_status "a signed-in customer who bought is refused when applying it to the cart" 4??

# --- first purchase, guest e-mail ---------------------------------------------------------------
GMAIL="guest-$SUF@harness.test"
buy "$WELCOME" "$GMAIL" ""
expect_status "a guest can use the welcome coupon" 2??
G1="$ORDER_ID"; set_status "$G1" paid
buy "$WELCOME" "  Guest-$SUF@HARNESS.test " ""
expect_status "the same e-mail with other case and spaces is refused" 4??
buy "$WELCOME" "other-$SUF@harness.test" ""
expect_status "another e-mail still gets the coupon" 2??

# The public cart endpoint never looks at e-mails: it answers the same, whoever bought.
mk_cart "$VARIANT" 1 ""
api_as "" POST "/api/v1/storefront/carts/$CART_ID/coupon" "$(jq -nc --arg c "$WELCOME" '{code:$c}')"
expect_status "a guest can put the coupon in the cart (checked at checkout)" 2??
expect_jq "the cart tells the theme the coupon is for a first purchase" '.discount_first_order_only == true'

# --- a canceled order does not burn the use -----------------------------------------------------
CMAIL="cancel-$SUF@harness.test"
buy "$WELCOME" "$CMAIL" ""
expect_status "order before the cancellation" 2??
set_status "$ORDER_ID" canceled
expect_status "the order is canceled" 2??
buy "$WELCOME" "$CMAIL" ""
expect_status "after a cancellation the same e-mail can use the coupon again" 2??

# --- two checkouts at the same time ------------------------------------------------------------
RMAIL="race-$SUF@harness.test"; RACE_DIR="$(mktemp -d)"
for n in 1 2 3; do
  mk_cart "$VARIANT" 1 ""; eval "RC$n=$CART_ID"
done
for n in 1 2 3; do
  eval "cid=\$RC$n"
  ( api_as "" POST /api/v1/storefront/checkout \
      "$(checkout_body "$cid" "$RMAIL" "$(jq -nc --arg c "$WELCOME" '{coupon_code:$c}')")"
    echo "$STATUS" > "$RACE_DIR/$n" ) &
done
wait
OKS="$(cat "$RACE_DIR"/* | grep -c '^2')"; rm -rf "$RACE_DIR"
[ "$OKS" = 1 ] && pass "three parallel checkouts of one e-mail: exactly one gets the coupon" || fail "parallel checkouts: $OKS got the coupon (expected 1)"

# --- per-customer limit of 2 --------------------------------------------------------------------
mk_customer "twice-$SUF@harness.test" || exit 2; D_TOKEN="$CUSTOMER_TOKEN"
buy "$TWICE" "twice-$SUF@harness.test" "$D_TOKEN"; expect_status "limit 2: first use" 2??
buy "$TWICE" "twice-$SUF@harness.test" "$D_TOKEN"; expect_status "limit 2: second use" 2??
buy "$TWICE" "twice-$SUF@harness.test" "$D_TOKEN"
expect_status "limit 2: third use is refused" 4??
expect_jq "the message says the customer already used it" '(tostring | test("already used"))'
buy "$TWICE" "someone-$SUF@harness.test" ""
expect_status "the limit is per customer: another buyer still uses it" 2??

# --- old coupons are unchanged ------------------------------------------------------------------
buy "$OLD" "first-$SUF@harness.test" "$A_TOKEN"; expect_status "old coupon, customer who already bought: first use" 2??
buy "$OLD" "first-$SUF@harness.test" "$A_TOKEN"; expect_status "old coupon: used again, no per-customer limit" 2??

# --- dates and buyer rules through the MCP ------------------------------------------------------
api POST /api/v1/admin/ai/tokens '{"name":"harness-coupons","scopes":["discounts"]}'
MCP_TOKEN="$(jqb '.token // empty')"
if [ -z "$MCP_TOKEN" ]; then
  fail "could not create an MCP token: HTTP $STATUS"
else
  mcp() { # TOOL ARGS_JSON -> BODY is the tool text, MCP_ERR is true when the tool refused
    api_as "$MCP_TOKEN" POST /api/v1/mcp "$(jq -nc --arg n "$1" --argjson a "$2" \
      '{jsonrpc:"2.0",id:1,method:"tools/call",params:{name:$n,arguments:$a}}')"
    MCP_ERR="$(jqb '(.result.isError // false) or (.error != null)')"
    BODY="$(printf '%s' "$BODY" | jq -r '.result.content[0].text // .error.message // empty' 2>/dev/null)"
  }
  FUT="$(date -u -d '+2 days' +%Y-%m-%dT%H:%M:%S+00:00)"; FUT2="$(date -u -d '+3 days' +%Y-%m-%dT%H:%M:%S+00:00)"
  PAST="$(date -u -d '-3 days' +%Y-%m-%dT%H:%M:%S+00:00)"; PAST2="$(date -u -d '-2 days' +%Y-%m-%dT%H:%M:%S+00:00)"
  FUTURE="FUT$UP"
  mcp create_discount "$(jq -nc --arg c "$FUTURE" --arg s "$FUT" --arg e "$FUT2" \
    '{code:$c,name:"Not yet",discount_type:"percentage",value:10,starts_at:$s,ends_at:$e,first_order_only:true,max_uses_per_customer:3}')"
  [ "$MCP_ERR" = false ] && pass "MCP create_discount accepts starts_at, ends_at and the buyer rules" || fail "MCP create_discount failed: ${BODY:0:300}"
  FUT_ID="$(jqb '.id // empty')"
  expect_jq "the created coupon keeps the dates and rules" '.starts_at != null and .ends_at != null and .first_order_only == true and .max_uses_per_customer == 3'
  mcp list_discounts '{}'
  expect_jq "list_discounts returns the dates and rules" "map(select(.code==\"$FUTURE\")) | .[0] | (.starts_at != null and .max_uses_per_customer == 3)"
  mk_cart "$VARIANT" 1 ""
  api_as "" POST "/api/v1/storefront/carts/$CART_ID/coupon" "$(jq -nc --arg c "$FUTURE" '{code:$c}')"
  expect_status "a coupon that has not started is refused" 4??
  expect_jq "the message says it is not valid yet" '(tostring | test("not valid yet"))'
  mcp create_discount "$(jq -nc --arg c "BADDATE$UP" --arg s "$FUT2" --arg e "$FUT" \
    '{code:$c,name:"Bad",discount_type:"percentage",value:10,starts_at:$s,ends_at:$e}')"
  [ "$MCP_ERR" = true ] && pass "MCP refuses an end date before the start date" || fail "MCP accepted ends_at before starts_at"
  mcp create_discount "$(jq -nc --arg c "NOOFFSET$UP" '{code:$c,name:"Bad",discount_type:"percentage",value:10,starts_at:"2026-03-01"}')"
  [ "$MCP_ERR" = true ] && pass "MCP refuses a date without an offset" || fail "MCP accepted a date without an offset"
  # Update replaces: send no dates, the window is cleared and the coupon works now.
  mcp update_discount "$(jq -nc --arg i "$FUT_ID" --arg c "$FUTURE" '{id:$i,code:$c,name:"Not yet",discount_type:"percentage",value:10}')"
  expect_jq "update without dates clears them and the buyer rules" '.starts_at == null and .ends_at == null and .first_order_only == false and .max_uses_per_customer == null'
  api_as "" POST "/api/v1/storefront/carts/$CART_ID/coupon" "$(jq -nc --arg c "$FUTURE" '{code:$c}')"
  expect_status "the coupon works once the dates are cleared" 2??
  # Expired window.
  mcp update_discount "$(jq -nc --arg i "$FUT_ID" --arg c "$FUTURE" --arg s "$PAST" --arg e "$PAST2" \
    '{id:$i,code:$c,name:"Over",discount_type:"percentage",value:10,starts_at:$s,ends_at:$e}')"
  [ "$MCP_ERR" = false ] && pass "MCP update sets a window in the past" || fail "MCP update failed: ${BODY:0:300}"
  mk_cart "$VARIANT" 1 ""
  api_as "" POST "/api/v1/storefront/carts/$CART_ID/coupon" "$(jq -nc --arg c "$FUTURE" '{code:$c}')"
  expect_status "an expired coupon is refused" 4??
fi
finish
