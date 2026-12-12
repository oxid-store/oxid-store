#!/usr/bin/env bash
# Helpers shared by up.sh, down.sh, seed.sh and the scenarios. Source it, do not run it.
#   source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"      (from a scenario: ../lib.sh)

HARNESS_HOME="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HARNESS_ROOT="$(cd "$HARNESS_HOME/../.." && pwd)"
HARNESS_BUILD="$HARNESS_HOME/.build"
HARNESS_POINTER="$HARNESS_BUILD/current"
PG_CONTAINER="${PG_CONTAINER:-oxidstore_postgres_dev}"

for tool in curl jq; do
  command -v "$tool" >/dev/null || { echo "harness: '$tool' is required" >&2; return 2 2>/dev/null || exit 2; }
done

# --- state -------------------------------------------------------------------------------------

# Loads the env file of the running harness (the one up.sh wrote). Fails when it is not up.
harness_load() {
  local file="${HARNESS_ENV_FILE:-}"
  if [ -z "$file" ] && [ -f "$HARNESS_POINTER" ]; then file="$(cat "$HARNESS_POINTER")/env"; fi
  if [ -z "$file" ] || [ ! -f "$file" ]; then
    echo "harness: not running. Start it with scripts/harness/up.sh" >&2
    return 1
  fi
  # shellcheck disable=SC1090
  . "$file"
}

# --- API ---------------------------------------------------------------------------------------

# api METHOD PATH [JSON_BODY]
# Calls the core with $API_TOKEN (when set). Sets STATUS (HTTP code) and BODY (response text).
# Prints "METHOD PATH -> STATUS" and the body when HARNESS_VERBOSE=1.
api() {
  local method="$1" path="$2" data="${3:-}" out
  local args=(-sS -m 60 -X "$method" -w $'\n%{http_code}' -H 'Accept: application/json')
  [ -n "${API_TOKEN:-}" ] && args+=(-H "Authorization: Bearer $API_TOKEN")
  [ -n "$data" ] && args+=(-H 'Content-Type: application/json' --data "$data")
  out="$(curl "${args[@]}" "$BASE_URL$path" 2>&1)" || true
  STATUS="${out##*$'\n'}"
  BODY="${out%$'\n'*}"
  case "$STATUS" in [0-9][0-9][0-9]) ;; *) BODY="$out"; STATUS=000 ;; esac
  if [ "${HARNESS_VERBOSE:-0}" = 1 ]; then echo "$method $path -> $STATUS" >&2; echo "$BODY" >&2; fi
}

# api_as TOKEN METHOD PATH [JSON_BODY]: one call with another token ("" means no token).
api_as() {
  local saved="${API_TOKEN:-}"; API_TOKEN="$1"; shift
  api "$@"
  API_TOKEN="$saved"
}

# api_upload PATH FILE: multipart upload of the field "file", as the Admin does for a plugin.
api_upload() {
  local out
  out="$(curl -sS -m 120 -w $'\n%{http_code}' -H "Authorization: Bearer ${API_TOKEN:-}" \
    -F "file=@$2" "$BASE_URL$1" 2>&1)" || true
  STATUS="${out##*$'\n'}"; BODY="${out%$'\n'*}"
}

# jqb FILTER: runs jq on $BODY, empty output when the body is not JSON.
jqb() { printf '%s' "$BODY" | jq -r "$1" 2>/dev/null; }

# --- Admin session -----------------------------------------------------------------------------

# admin_login: signs in with the harness admin (created by up.sh with the project's create_admin
# task) and exports ADMIN_TOKEN. The harness starts the core with ADMIN_LOGIN_CODE=off, so no code.
admin_login() {
  local body cache="${HARNESS_DIR:-/nonexistent}/admin_token"
  # The sign-in is rate limited, so the token is kept for the next scenario (same throwaway folder).
  if [ -f "$cache" ]; then
    api_as "$(cat "$cache")" GET /api/v1/admin/auth/me
    if [ "$STATUS" = 200 ]; then ADMIN_TOKEN="$(cat "$cache")"; API_TOKEN="$ADMIN_TOKEN"; return 0; fi
  fi
  body="$(jq -nc --arg e "$ADMIN_EMAIL" --arg p "$ADMIN_PASSWORD" '{email:$e,password:$p}')"
  api_as "" POST /api/v1/admin/auth/login "$body"
  ADMIN_TOKEN="$(jqb '.token // empty')"
  [ -n "$ADMIN_TOKEN" ] || { echo "harness: admin login failed (HTTP $STATUS)" >&2; return 1; }
  (umask 077; printf '%s' "$ADMIN_TOKEN" > "$cache") 2>/dev/null || true
  API_TOKEN="$ADMIN_TOKEN"
}

# rand: a short random lowercase token, for unique names.
rand() { local s; s="$(head -c 4000 /dev/urandom | LC_ALL=C tr -dc 'a-z0-9')"; printf '%s' "${s:0:${1:-6}}"; }

# --- Sample data (all through the API) ---------------------------------------------------------

# mk_product TITLE PRICE_CENTS STOCK [EXTRA_JSON]
# Creates an active product with one variant. Sets PRODUCT_ID, PRODUCT_SLUG, VARIANT_ID.
# EXTRA_JSON is merged into the product body (status, tags, price_on_request, collection_ids ...).
mk_product() {
  local title="$1" price="$2" stock="$3" extra="${4:-{\}}" body
  body="$(jq -nc --arg t "$title" --argjson x "$extra" '{title:$t,status:"active"} + $x')"
  api POST /api/v1/admin/products "$body"
  PRODUCT_ID="$(jqb '.id // empty')"; PRODUCT_SLUG="$(jqb '.slug // empty')"
  [ -n "$PRODUCT_ID" ] || { echo "mk_product: HTTP $STATUS $BODY" >&2; return 1; }
  body="$(jq -nc --arg s "SKU-$(rand 8)" --arg t "$title" --argjson p "$price" --argjson q "$stock" \
    '{sku:$s,title:$t,price_cents:$p,stock_quantity:$q,weight_grams:300}')"
  api POST "/api/v1/admin/products/$PRODUCT_ID/variants" "$body"
  VARIANT_ID="$(jqb '.id // empty')"
  [ -n "$VARIANT_ID" ] || { echo "mk_product variant: HTTP $STATUS $BODY" >&2; return 1; }
}

# mk_customer: registers a customer. Sets CUSTOMER_EMAIL, CUSTOMER_TOKEN, CUSTOMER_ID.
mk_customer() {
  CUSTOMER_EMAIL="${1:-customer-$(rand 6)@harness.test}"
  local pw="Pw-$(rand 12)"
  local try
  for try in 1 2 3 4 5; do  # registration is limited to 5 a minute: wait and try again on a 429
    api_as "" POST /api/v1/storefront/auth/register \
      "$(jq -nc --arg e "$CUSTOMER_EMAIL" --arg p "$pw" '{name:"Harness Customer",email:$e,password:$p}')"
    [ "$STATUS" = 429 ] || break
    sleep 15
  done
  CUSTOMER_TOKEN="$(jqb '.token // empty')"; CUSTOMER_ID="$(jqb '.user.id // empty')"
  CUSTOMER_PASSWORD="$pw"
  [ -n "$CUSTOMER_TOKEN" ] || { echo "mk_customer: HTTP $STATUS $BODY" >&2; return 1; }
}

# mk_cart VARIANT_ID QTY [TOKEN]: creates a cart with one line. Sets CART_ID.
mk_cart() {
  api_as "${3:-}" POST /api/v1/storefront/carts '{}'
  CART_ID="$(jqb '.id // empty')"
  [ -n "$CART_ID" ] || { echo "mk_cart: HTTP $STATUS $BODY" >&2; return 1; }
  api_as "${3:-}" POST "/api/v1/storefront/carts/$CART_ID/items" \
    "$(jq -nc --arg v "$1" --argjson q "$2" '{variant_id:$v,quantity:$q}')"
}

# checkout_body CART_ID EMAIL [EXTRA_JSON]: a checkout request with a Brazilian address.
checkout_body() {
  jq -nc --arg c "$1" --arg e "$2" --argjson x "${3:-{\}}" '{
    cart_id:$c, customer_email:$e,
    shipping_address:{recipient_name:"Harness Customer",zip:"01310100",street:"Av Paulista",number:"1000",
                      neighborhood:"Bela Vista",city:"Sao Paulo",state:"SP",country:"BR"}} + $x'
}

# remove_all_plugins: deletes every installed plugin (the harness database is throwaway).
remove_all_plugins() {
  api GET /api/v1/admin/plugins
  local slug
  for slug in $(jqb '(if type=="array" then . else (.items // .plugins // []) end)[]?.slug'); do
    api DELETE "/api/v1/admin/plugins/$slug"
  done
}

# install_plugin FILE.oxid SLUG [CONFIG_JSON]: the same calls the Admin makes (upload, config, toggle).
install_plugin() {
  api_upload /api/v1/admin/plugins/upload "$1" || true
  case "$STATUS" in 2??) ;; *) echo "install_plugin: upload HTTP $STATUS $BODY" >&2; return 1 ;; esac
  [ -n "${3:-}" ] && { api PUT "/api/v1/admin/plugins/$2/config" "$3"; case "$STATUS" in 2??) ;; *) echo "install_plugin: config HTTP $STATUS $BODY" >&2; return 1 ;; esac; }
  api PATCH "/api/v1/admin/plugins/$2/toggle" '{"is_active":true}'
  case "$STATUS" in 2??) ;; *) echo "install_plugin: toggle HTTP $STATUS $BODY" >&2; return 1 ;; esac
}

# core_has PATTERN: true when this checkout's core source mentions PATTERN (feature detection).
core_has() { grep -rqs -- "$1" "$HARNESS_ROOT/core/src"; }

# --- Test output -------------------------------------------------------------------------------

PASSES=0; FAILS=0; SKIPS=0
pass() { PASSES=$((PASSES + 1)); echo "PASS: $*"; }
fail() { FAILS=$((FAILS + 1)); echo "FAIL: $*"; }
skip() { SKIPS=$((SKIPS + 1)); echo "SKIP: $*"; }

# ok DESCRIPTION CMD...: PASS when the command succeeds.
ok() { local d="$1"; shift; if "$@"; then pass "$d"; else fail "$d"; fi; }

# expect_status DESCRIPTION CODE...: PASS when the last api call returned one of the codes (or 2xx/4xx patterns).
expect_status() {
  local d="$1" c; shift
  for c in "$@"; do
    case "$STATUS" in $c) pass "$d (HTTP $STATUS)"; return 0 ;; esac
  done
  fail "$d: expected HTTP $*, got $STATUS: ${BODY:0:300}"
}

# expect_jq DESCRIPTION FILTER: PASS when the jq filter is true for the last body.
expect_jq() {
  if [ "$(jqb "$2")" = true ]; then pass "$1"; else fail "$1: '$2' is not true for: ${BODY:0:300}"; fi
}

# finish: prints the totals and exits non-zero when anything failed.
finish() {
  echo "-- $(basename "${0:-scenario}"): $PASSES passed, $FAILS failed, $SKIPS skipped"
  [ "$FAILS" -eq 0 ]
  exit $?
}

# skip_scenario MESSAGE: the whole scenario cannot run here. Exits 0 with a clear SKIP line.
skip_scenario() { echo "SKIP: $*"; echo "-- $(basename "${0:-scenario}"): skipped"; exit 0; }
