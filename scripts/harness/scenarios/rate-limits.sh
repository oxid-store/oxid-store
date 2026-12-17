#!/usr/bin/env bash
# The public buying routes answer 429 once one address used up its limit, and other addresses keep
# working. Each route is called from its own documentation-range address (the harness core trusts
# X-Forwarded-For from loopback), so nothing here counts against the other scenarios.
# up.sh raises CART and CHECKOUT to 100; the rest runs with the defaults.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/_init.sh"
core_has 'RATE_LIMIT_CHECKOUT' || skip_scenario "this checkout has no limits on the buying routes"

hit() { # IP METHOD PATH -> status
  curl -s -o /dev/null -w '%{http_code}' -m 15 -X "$2" -H "X-Forwarded-For: $1" \
    -H 'Content-Type: application/json' --data '{}' "$BASE_URL/api/v1/storefront$3"
}
check() { # NAME MAX IP METHOD PATH
  local name="$1" max="$2" ip="$3" method="$4" path="$5" i code
  for i in $(seq 1 "$max"); do
    code="$(hit "$ip" "$method" "$path")"
    [ "$code" != 429 ] || { fail "$name: blocked on call $i of $max"; return; }
  done
  code="$(hit "$ip" "$method" "$path")"
  [ "$code" = 429 ] && pass "$name: HTTP 429 after $max calls" || fail "$name: call $((max + 1)) answered $code"
}

id=00000000-0000-0000-0000-000000000000
check "cart" 100 198.51.100.11 POST /carts
check "checkout" 100 198.51.100.12 POST /checkout
check "payment" 10 198.51.100.13 POST "/orders/$id/pay"
code="$(hit 198.51.100.13 POST /subscriptions)"
[ "$code" = 429 ] && pass "subscribe shares the payment limit" || fail "subscribe answered $code"
code="$(hit 198.51.100.99 POST "/orders/$id/pay")"
[ "$code" != 429 ] && pass "another address can still pay" || fail "another address was blocked"
check "shipping quote" 60 198.51.100.14 POST /shipping/rates
check "zip lookup" 60 198.51.100.15 GET /address/abc
check "order messages" 20 198.51.100.16 POST "/orders/$id/messages"
finish
