#!/usr/bin/env bash
# The storefront API contract (docs/COMPATIBILITY.md): what the storefront answers must keep every key
# and type it had in the frozen shapes, `scripts/harness/contract/storefront.shapes.json`. A key the
# store adds is fine; a key that goes missing or changes type fails here, before a release.
#
#   scenarios/contract.sh                      compare with the frozen shapes
#   CONTRACT_UPDATE=1 scenarios/contract.sh    write the shapes again (review the git diff: it must only grow)
#
# Needs a payment method to place an order (HARNESS_ENV=development gives pix-mock); skips without one.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/_init.sh"

api_as "" GET /api/v1/storefront/payment-methods
printf '%s' "$BODY" | grep -q 'pix-mock' || skip_scenario "no payment method: start the harness with HARNESS_ENV=development"

CONTRACT_DIR="$SCEN_DIR/../contract"
FROZEN="$CONTRACT_DIR/storefront.shapes.json"
SF=/api/v1/storefront
TMP="$(mktemp -d "${TMPDIR:-/tmp}/oxid-contract.XXXXXXXX")"
trap 'rm -rf "$TMP"' EXIT
echo '{}' > "$TMP/shapes.json"

# capture NAME METHOD PATH [JSON] [TOKEN]: one call, which must succeed; its shape is kept under NAME.
capture() {
  local name="$1" method="$2" path="$3" data="${4:-}" token="${5:-}"
  api_as "$token" "$method" "$path" "$data"
  if [ "${STATUS:0:1}" != 2 ]; then fail "$name: HTTP $STATUS $BODY"; return 1; fi
  printf '%s' "$BODY" | jq -L "$CONTRACT_DIR" 'include "shape"; shape' > "$TMP/one.json" 2>/dev/null \
    || { fail "$name: the answer is not JSON"; return 1; }
  jq --arg n "$name" --slurpfile s "$TMP/one.json" '.[$n] = $s[0]' "$TMP/shapes.json" > "$TMP/next.json" && mv "$TMP/next.json" "$TMP/shapes.json"
}

# --- data with something in every list --------------------------------------------------------
S="$(rand 4)"
api POST /api/v1/admin/manufacturers "$(jq -nc --arg n "Contract maker $S" '{name:$n,website:"https://example.com"}')"
MAKER_ID="$(jqb '.id // empty')"
api POST /api/v1/admin/collections "$(jq -nc --arg n "Contract collection $S" '{name:$n,description:"For the contract"}')"
COLLECTION_ID="$(jqb '.id // empty')"
mk_product "Contract product $S" 5990 25 "$(jq -nc --arg c "$COLLECTION_ID" --arg m "$MAKER_ID" \
  '{collection_ids:[$c],tags:["contract"],manufacturer_id:$m,brand:"Contract",description:"A product for the contract",seo_title:"Contract",seo_description:"Contract"}')"
PRODUCT_ID_C="$PRODUCT_ID"; SLUG="$PRODUCT_SLUG"; VARIANT="$VARIANT_ID"
api POST "/api/v1/admin/products/$PRODUCT_ID_C/variants" "$(jq -nc --arg s "SKU-$(rand 8)" '{sku:$s,title:"Second",price_cents:6490,compare_at_price_cents:7990,stock_quantity:10,weight_grams:320,height_cm:5,width_cm:10,length_cm:20}')"
# A product picture (a 1x1 PNG), so the image list has an item.
python3 -I -c "
import base64,sys
open(sys.argv[1],'wb').write(base64.b64decode('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=='))" "$TMP/pic.png"
api_upload "/api/v1/admin/products/$PRODUCT_ID_C/images" "$TMP/pic.png"
[ "${STATUS:0:1}" = 2 ] || echo "note: product picture not attached (HTTP $STATUS), images stay out of the shapes" >&2
api POST /api/v1/admin/discounts "$(jq -nc --arg c "CONTRACT$S" '{code:$c,name:"Contract 10%",discount_type:"percentage",value:10}')"
COUPON="CONTRACT$S"
mk_customer "contract-$S@harness.test" || exit 2
TOKEN="$CUSTOMER_TOKEN"; EMAIL="$CUSTOMER_EMAIL"; PASSWORD="$CUSTOMER_PASSWORD"

# --- the public part ------------------------------------------------------------------------
capture "GET /status"                 GET "$SF/status"
capture "GET /settings"               GET "$SF/settings"
capture "GET /collections"            GET "$SF/collections"
capture "GET /manufacturers"          GET "$SF/manufacturers"
capture "GET /products"               GET "$SF/products?per_page=20"
capture "GET /products/{slug}"        GET "$SF/products/$SLUG"
capture "GET /payment-methods"        GET "$SF/payment-methods"
capture "GET /installments"           GET "$SF/installments?total_cents=10000"

# --- sign in and the account ----------------------------------------------------------------
capture "POST /auth/register"         POST "$SF/auth/register" "$(jq -nc --arg e "contract2-$S@harness.test" '{name:"Contract Two",email:$e,password:"Pw-contract-12345"}')"
capture "POST /auth/login"            POST "$SF/auth/login" "$(jq -nc --arg e "$EMAIL" --arg p "$PASSWORD" '{email:$e,password:$p}')"
capture "GET /auth/me"                GET "$SF/auth/me" "" "$TOKEN"
capture "POST /account/addresses"     POST "$SF/account/addresses" '{"recipient_name":"Contract","zip":"01310100","street":"Av Paulista","number":"1000","neighborhood":"Bela Vista","city":"Sao Paulo","state":"SP","country":"BR"}' "$TOKEN"
capture "GET /account/addresses"      GET "$SF/account/addresses" "" "$TOKEN"
capture "GET /account/marketing"      GET "$SF/account/marketing" "" "$TOKEN"

# --- cart, checkout and the order ------------------------------------------------------------
capture "POST /carts"                 POST "$SF/carts" '{}' "$TOKEN"
CART_ID="$(jqb '.id // empty')"
capture "POST /carts/{id}/items"      POST "$SF/carts/$CART_ID/items" "$(jq -nc --arg v "$VARIANT" '{variant_id:$v,quantity:2}')" "$TOKEN"
capture "POST /carts/{id}/coupon"     POST "$SF/carts/$CART_ID/coupon" "$(jq -nc --arg c "$COUPON" '{code:$c}')" "$TOKEN"
capture "GET /carts/{id}"             GET "$SF/carts/$CART_ID" "" "$TOKEN"
capture "POST /checkout"              POST "$SF/checkout" "$(checkout_body "$CART_ID" "$EMAIL" '{"payment_plugin_id":"pix-mock","payment_method":"pix"}')" "$TOKEN"
ORDER_ID="$(jqb '.id // empty')"
capture "GET /orders"                 GET "$SF/orders" "" "$TOKEN"
capture "GET /orders/{id}"            GET "$SF/orders/$ORDER_ID" "" "$TOKEN"
capture "GET /orders/{id}/after-sales" GET "$SF/orders/$ORDER_ID/after-sales" "" "$TOKEN"
capture "GET /account/export"         GET "$SF/account/export" "" "$TOKEN"

# --- compare or write --------------------------------------------------------------------------
if [ "${CONTRACT_UPDATE:-0}" = 1 ]; then
  jq -S . "$TMP/shapes.json" > "$FROZEN"
  echo "wrote $FROZEN ($(jq 'length' "$FROZEN") endpoints): review the git diff, it must only grow"
  finish
fi

[ -f "$FROZEN" ] || { fail "no frozen shapes at $FROZEN (CONTRACT_UPDATE=1 writes them)"; finish; }
while IFS= read -r name; do
  if ! jq -e --arg n "$name" 'has($n)' "$TMP/shapes.json" >/dev/null; then
    fail "$name: not captured in this run"; continue
  fi
  PROBLEMS="$(jq -n -r -L "$CONTRACT_DIR" --arg n "$name" --slurpfile f "$FROZEN" --slurpfile c "$TMP/shapes.json" \
    'include "shape"; problems($f[0][$n]; $c[0][$n]; $n) | .[]')"
  if [ -z "$PROBLEMS" ]; then pass "$name keeps every key and type it had"
  else fail "$name broke the contract:"; printf '  %s\n' "$PROBLEMS"; fi
done < <(jq -r 'keys[]' "$FROZEN")
finish
