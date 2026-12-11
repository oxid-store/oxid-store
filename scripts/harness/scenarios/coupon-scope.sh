#!/usr/bin/env bash
# A coupon limited to a tag discounts only matching lines, and is refused when no line matches.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/_init.sh"

core_has 'CouponScope' || skip_scenario "coupon scope is not in this checkout yet (PR #83, feat/coupon-scope)"

TAG="scope-$SUF"
mk_product "Tagged $SUF" 10000 10 "$(jq -nc --arg t "$TAG" '{tags:[$t]}')" || exit 2; TAGGED="$VARIANT_ID"
mk_product "Plain $SUF" 5000 10 || exit 2; PLAIN="$VARIANT_ID"

api POST /api/v1/admin/discounts "$(jq -nc --arg c "SCOPE$SUF" --arg t "$TAG" \
  '{code:$c,name:"Scoped 20%",discount_type:"percentage",value:20,scope:[{kind:"tag",target:$t}]}')"
expect_status "scoped coupon is created" 2??
CODE="SCOPE$(echo "$SUF" | tr a-z A-Z)"
api POST /api/v1/admin/discounts "$(jq -nc --arg c "ALL$SUF" '{code:$c,name:"Store 10%",discount_type:"percentage",value:10}')"
ALL="ALL$(echo "$SUF" | tr a-z A-Z)"

# Only a non-matching line: refused.
mk_cart "$PLAIN" 1 ""
api_as "" POST "/api/v1/storefront/carts/$CART_ID/coupon" "$(jq -nc --arg c "$CODE" '{code:$c}')"
expect_status "scoped coupon is refused when no line matches" 4??
api_as "" GET "/api/v1/storefront/carts/$CART_ID"
expect_jq "no discount was applied" '.discount_cents == 0'

# Mixed cart: discount is 20% of the tagged line only (2000), not of the whole cart (3000).
mk_cart "$TAGGED" 1 ""; MIXED="$CART_ID"
api_as "" POST "/api/v1/storefront/carts/$MIXED/items" "$(jq -nc --arg v "$PLAIN" '{variant_id:$v,quantity:1}')"
api_as "" POST "/api/v1/storefront/carts/$MIXED/coupon" "$(jq -nc --arg c "$CODE" '{code:$c}')"
expect_status "scoped coupon applies when a line matches" 2??
api_as "" GET "/api/v1/storefront/carts/$MIXED"
expect_jq "the discount is 20% of the tagged line only" '.discount_cents == 2000'

# Whole-store coupon on the plain cart works (10% of 5000).
api_as "" DELETE "/api/v1/storefront/carts/$MIXED/coupon"
api_as "" POST "/api/v1/storefront/carts/$MIXED/coupon" "$(jq -nc --arg c "$ALL" '{code:$c}')"
expect_status "whole-store coupon applies" 2??
api_as "" GET "/api/v1/storefront/carts/$MIXED"
expect_jq "the discount is 10% of everything (1500)" '.discount_cents == 1500'
finish
