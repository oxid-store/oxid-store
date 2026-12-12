#!/usr/bin/env bash
# Fills the running harness store with sample data, through the Admin and Storefront API:
# store settings, a collection, a tag, products with variants and stock (no images), a
# "price on request" product, a draft, two coupons (whole store and scoped) and a customer.
# Safe to run more than once: names carry a random suffix.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib.sh
. "$HERE/lib.sh"
harness_load
admin_login
S="$(rand 4)"

api PUT /api/v1/admin/settings "$(jq -nc '{store_name:"Harness Store",price_request_url:"https://wa.me/5511999990000",shipping_origin_zip:"01001000",default_currency:"BRL"}')"
[ "${STATUS:0:1}" = 2 ] || { echo "settings: HTTP $STATUS $BODY" >&2; exit 1; }
echo "settings: store name, price request link and origin ZIP set"

api POST /api/v1/admin/collections "$(jq -nc --arg n "Harness collection $S" '{name:$n}')"
COLLECTION_ID="$(jqb '.id // empty')"; COLLECTION_SLUG="$(jqb '.slug // empty')"
[ -n "$COLLECTION_ID" ] || { echo "collection: HTTP $STATUS $BODY" >&2; exit 1; }
echo "collection: $COLLECTION_SLUG"

TAG="harness-tag-$S"
mk_product "Harness T-shirt $S" 5990 25 "$(jq -nc --arg c "$COLLECTION_ID" --arg t "$TAG" '{collection_ids:[$c],tags:[$t],description:"Cotton T-shirt"}')"
echo "product: $PRODUCT_SLUG (tag $TAG, collection $COLLECTION_SLUG, stock 25)"
TSHIRT_ID="$PRODUCT_ID"
api POST "/api/v1/admin/products/$TSHIRT_ID/variants" "$(jq -nc --arg s "SKU-$(rand 8)" '{sku:$s,title:"Size G",price_cents:6490,stock_quantity:10,weight_grams:320}')"
echo "variant: second variant added to $PRODUCT_SLUG"
mk_product "Harness Mug $S" 3500 100 '{"description":"Ceramic mug"}'
echo "product: $PRODUCT_SLUG (no tag, stock 100)"
mk_product "Harness Custom Desk $S" 0 0 '{"price_on_request":true,"description":"Made to order"}'
echo "product: $PRODUCT_SLUG (price on request)"
mk_product "Harness Draft $S" 1000 5 '{"status":"draft"}'
echo "product: $PRODUCT_SLUG (draft)"

api POST /api/v1/admin/discounts "$(jq -nc --arg c "STORE$S" '{code:$c,name:"Whole store 10%",discount_type:"percentage",value:10}')"
echo "coupon: STORE$(echo "$S" | tr a-z A-Z) (10% whole store) HTTP $STATUS"
api POST /api/v1/admin/discounts "$(jq -nc --arg c "TAG$S" --arg t "$TAG" '{code:$c,name:"Tag 20%",discount_type:"percentage",value:20,scope:[{kind:"tag",target:$t}]}')"
echo "coupon: TAG$(echo "$S" | tr a-z A-Z) (20%, only products tagged $TAG) HTTP $STATUS"

mk_customer "customer-$S@harness.test"
echo "customer: $CUSTOMER_EMAIL (password kept out of the output)"
echo "seed done"
