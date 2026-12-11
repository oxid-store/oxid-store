#!/usr/bin/env bash
# A draft product is hidden from the public API; its preview link works, and a bad or expired token does not.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/_init.sh"

mk_product "Draft $SUF" 1500 3 '{"status":"draft"}' || exit 2
SLUG="$PRODUCT_SLUG"; PID="$PRODUCT_ID"

api_as "" GET "/api/v1/storefront/products/$SLUG"
expect_status "draft product is 404 on the public API" 404
api_as "" GET "/api/v1/storefront/products?search=$SLUG"
expect_jq "draft product is not in the public list" '(.items // []) | map(.slug) | index("'"$SLUG"'") == null'

api POST "/api/v1/admin/products/$PID/preview-link" '{}'
if [ "${STATUS:0:1}" != 2 ]; then
  skip_scenario "no preview link in this checkout (HTTP $STATUS)"
fi
LINK="$(jqb '.path // .url // .link // (. | strings) // empty')"
TOKEN="${LINK##*preview=}"
if [ -z "$LINK" ] || [ "$TOKEN" = "$LINK" ]; then fail "could not read the preview token from: ${BODY:0:200}"; finish; fi

api_as "" GET "/api/v1/storefront/products/$SLUG?preview=$TOKEN"
expect_status "preview link shows the draft" 200
expect_jq "the draft comes back with status draft" '.status == "draft"'

api_as "" GET "/api/v1/storefront/products/$SLUG?preview=${TOKEN%%.*}.badsignature"
expect_status "a bad signature is refused" 401 403 404
api_as "" GET "/api/v1/storefront/products/$SLUG?preview=garbage"
expect_status "a garbage token is refused" 401 403 404
EXPIRED="$(( $(date +%s) - 10 )).${TOKEN#*.}"
api_as "" GET "/api/v1/storefront/products/$SLUG?preview=$EXPIRED"
expect_status "a token with a changed expiry is refused" 401 403 404

# The token is for one product only.
mk_product "Other draft $SUF" 1500 3 '{"status":"draft"}' || exit 2
api_as "" GET "/api/v1/storefront/products/$PRODUCT_SLUG?preview=$TOKEN"
expect_status "the token of one product does not open another" 401 403 404
finish
