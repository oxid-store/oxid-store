#!/usr/bin/env bash
# Sign in with Google (OpenID Connect): the button flag, the full flow against the fake provider in
# scripts/harness/fake-oidc/, account linking, and the refusals.
# The core reads the fake provider's address (SOCIAL_LOGIN_TEST_OIDC_URL) only outside production,
# so the flow part needs HARNESS_ENV=development; in production mode only the first part runs.
# It uses about 25 of the 30 sign-in starts an address gets in 15 minutes, and the settings it saves
# stay: run it once per harness (down.sh, up.sh for another run).
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/_init.sh"
core_has "social_login" || skip_scenario "this checkout has no social login"

ADMIN="/api/v1/admin/social-login/google"
START="/api/v1/storefront/auth/google/start"
CALLBACK_PATH="/api/v1/storefront/auth/google/callback"
SECRET_VALUE="harness-secret-$(rand 16)"
CLIENT_ID="harness-client-$SUF.apps.example"
# What the theme keeps in sessionStorage: random, 32 to 128 URL-safe characters.
BINDING="$(rand 40)"
SEEN="$HARNESS_DIR/social-login-bodies.$SUF"
: > "$SEEN"
note() { printf '%s\n' "$BODY" >> "$SEEN"; }

# --- not configured --------------------------------------------------------------------------
# The settings stay in the database, and there is no way to clear a secret over the API, so this
# part only makes sense on a store that no earlier run configured. Use a fresh harness (down, up).
api GET "$ADMIN"; note
REDIRECT_URI="$(jqb .redirect_uri)"
STORE_ORIGIN="${REDIRECT_URI%"$CALLBACK_PATH"}"
if [ "$(jqb .has_secret)" = false ]; then
  api_as "" GET /api/v1/storefront/settings; note
  expect_jq "not configured: social_logins is an empty list" '.social_logins == []'
  api_as "" GET "$START"; note
  expect_status "not configured: start is refused" 400
  api_as "" POST /api/v1/storefront/auth/exchange '{"login_code":"nope"}'
  expect_status "exchange of an unknown login code is refused" 400
  api GET "$ADMIN"; note
  expect_jq "admin view: off, no secret, redirect URI is the store's callback" \
    ".enabled == false and .has_secret == false and .ready == false and (.redirect_uri | endswith(\"$CALLBACK_PATH\"))"
  api PUT "$ADMIN" "$(jq -nc '{enabled:true}')"
  expect_status "turning it on without client id and secret is refused" 400
  api PUT "$ADMIN" "$(jq -nc --arg c "$CLIENT_ID" '{enabled:false,client_id:$c}')"; note
  expect_status "saving only the client id works" 200
  api_as "" GET /api/v1/storefront/settings; note
  expect_jq "client id only: still no button" '.social_logins == []'
else
  skip "the store was configured by an earlier run: the not-configured checks need a fresh harness"
fi

# The other sign-in keeps working whatever happens here.
api_as "" GET /api/v1/storefront/settings
expect_jq "customer_login_mode is still reported" '.customer_login_mode | type == "string"'

# --- configured and enabled -------------------------------------------------------------------
api PUT "$ADMIN" "$(jq -nc --arg c "$CLIENT_ID" --arg s "$SECRET_VALUE" '{enabled:true,client_id:$c,client_secret:$s}')"; note
expect_status "configured and enabled" 200
expect_jq "admin view: ready, secret shown only as saved" '.ready == true and .has_secret == true and (has("client_secret") | not)'
api GET "$ADMIN"; note
expect_jq "admin GET never returns the secret" 'has("client_secret") | not'
api_as "" GET /api/v1/storefront/settings; note
expect_jq "public settings list google" '.social_logins == ["google"]'

api PUT "$ADMIN" "$(jq -nc --arg c "$CLIENT_ID" '{enabled:true,client_id:$c}')"; note
expect_status "saving again without a secret keeps the saved one" 200
expect_jq "the secret is still saved" '.has_secret == true and .ready == true'

# return_to allowlist (works in every mode).
api_as "" GET "$START?binding=$BINDING&return_to=https://evil.example/steal"; note
expect_status "return_to on another site is refused" 400
api_as "" GET "$START?binding=$BINDING&return_to=//evil.example"
expect_status "protocol-relative return_to is refused" 400
api_as "" GET "$START?binding=$BINDING&return_to=javascript:alert(1)"
expect_status "javascript: return_to is refused" 400
api_as "" GET "$START?binding=$BINDING&return_to=${STORE_ORIGIN}@evil.example/"
expect_status "return_to with a user name is refused" 400

api_as "" GET "$START?return_to=$STORE_ORIGIN/account"
expect_status "start without binding is refused" 400
api_as "" GET "$START?binding=short&return_to=$STORE_ORIGIN/account"
expect_status "start with a binding shorter than 32 characters is refused" 400

if [ "${ENV_NAME:-production}" = production ] || [ -z "${OIDC_URL:-}" ]; then
  echo "SKIP: the flow part needs the fake provider: run up.sh with HARNESS_ENV=development"
  rm -f "$SEEN"; finish
fi

# --- the flow, against the fake provider ---------------------------------------------------------
oidc() { curl -sS -m 20 -X POST -H 'Content-Type: application/json' --data "$1" "$OIDC_URL/_control" >/dev/null; }
oidc "$(jq -nc --arg c "$CLIENT_ID" --arg s "$SECRET_VALUE" '{expect_client_id:$c,expect_client_secret:$s,nonce:"ok"}')"
RETURN_TO="$STORE_ORIGIN/account"

# flow EMAIL VERIFIED SUB: runs start -> provider -> callback. Sets CB_STATUS and CB_LOCATION.
flow() {
  oidc "$(jq -nc --arg e "$1" --argjson v "$2" --arg s "$3" '{email:$e,email_verified:$v,sub:$s,name:"Harness Google"}')"
  api_as "" GET "$START?binding=$BINDING&return_to=$RETURN_TO"; note
  local auth; auth="$(jqb .authorization_url)"
  [ -n "$auth" ] || { CB_STATUS=000; CB_LOCATION=""; return 1; }
  local to_cb; to_cb="$(curl -sS -m 20 -o /dev/null -w '%{redirect_url}' "$auth")"; echo "$to_cb" >> "$SEEN"
  local path="${to_cb#"$STORE_ORIGIN"}"
  local out; out="$(curl -sS -m 30 -o /dev/null -w '%{http_code} %{redirect_url}' "$BASE_URL$path")"
  CB_STATUS="${out%% *}"; CB_LOCATION="${out#* }"; echo "$CB_LOCATION" >> "$SEEN"
}
code_of() { printf '%s' "$1" | sed -n 's/.*[?&]login_code=\([^&]*\).*/\1/p'; }

api_as "" GET "$START?binding=$BINDING&return_to=$RETURN_TO"
expect_jq "start returns Google's address with PKCE, state and nonce" \
  '.authorization_url | (contains("code_challenge_method=S256") and contains("state=") and contains("nonce=") and contains("response_type=code") and contains("scope=openid%20email%20profile"))'
expect_jq "the redirect URI sent is the one the Admin shows" ".authorization_url | contains(\"redirect_uri=$(jq -rn --arg u "$REDIRECT_URI" '$u|@uri')\")"

NEW_EMAIL="google-$SUF@harness.test"
flow "$NEW_EMAIL" true "sub-$SUF-1"
[ "$CB_STATUS" = 302 ] && pass "callback redirects (302)" || fail "callback status $CB_STATUS"
case "$CB_LOCATION" in "$RETURN_TO"?login_code=*) pass "redirects to return_to with a login_code" ;; *) fail "unexpected location: ${CB_LOCATION:0:120}" ;; esac
case "$CB_LOCATION" in *token*|*Bearer*|*eyJ*) fail "the session token is in the URL" ;; *) pass "no session token in the URL" ;; esac
CODE1="$(code_of "$CB_LOCATION")"
curl -sS -m 10 "$OIDC_URL/_state" | jq -e '.last_pkce_ok == true and .last_client_ok == true' >/dev/null \
  && pass "the provider saw the right PKCE verifier and client secret" || fail "PKCE or client secret not as expected"

api_as "" POST /api/v1/storefront/auth/exchange "$(jq -nc --arg c "$CODE1" --arg b "$BINDING" '{login_code:$c,binding:$b}')"; note
expect_jq "exchange returns a customer session for the new e-mail" ".token | length > 20"
expect_jq "the customer has the e-mail from Google and role customer" ".user.email == \"$NEW_EMAIL\" and .user.role == \"customer\""
TOKEN1="$(jqb .token)"; ID1="$(jqb .user.id)"
api_as "$TOKEN1" GET /api/v1/storefront/auth/me
expect_status "the session works on the customer API" 200
api_as "$TOKEN1" GET /api/v1/admin/orders
expect_status "the session is refused by the Admin API" 401

api_as "" POST /api/v1/storefront/auth/exchange "$(jq -nc --arg c "$CODE1" --arg b "$BINDING" '{login_code:$c,binding:$b}')"
expect_status "a login code cannot be used twice" 400
api_as "" POST /api/v1/storefront/auth/exchange '{"login_code":""}'
expect_status "an empty login code is refused" 400

# The binding ties the code to the browser that started the sign-in.
flow "$NEW_EMAIL" true "sub-$SUF-1"
BCODE="$(code_of "$CB_LOCATION")"
api_as "" POST /api/v1/storefront/auth/exchange "$(jq -nc --arg c "$BCODE" '{login_code:$c}')"
expect_status "exchange without binding is refused" 400
api_as "" POST /api/v1/storefront/auth/exchange "$(jq -nc --arg c "$BCODE" --arg b "$BINDING" '{login_code:$c,binding:$b}')"
expect_status "the code was consumed by the refused exchange" 400
flow "$NEW_EMAIL" true "sub-$SUF-1"
BCODE="$(code_of "$CB_LOCATION")"
api_as "" POST /api/v1/storefront/auth/exchange "$(jq -nc --arg c "$BCODE" --arg b "$(rand 40)" '{login_code:$c,binding:$b}')"
expect_status "exchange with the wrong binding is refused" 400
api_as "" POST /api/v1/storefront/auth/exchange "$(jq -nc --arg c "$BCODE" --arg b "$BINDING" '{login_code:$c,binding:$b}')"
expect_status "a code is not usable again after a wrong binding" 400

# The same Google account again: the same customer.
flow "$NEW_EMAIL" true "sub-$SUF-1"
api_as "" POST /api/v1/storefront/auth/exchange "$(jq -nc --arg c "$(code_of "$CB_LOCATION")" --arg b "$BINDING" '{login_code:$c,binding:$b}')"; note
expect_jq "same Google account returns the same customer" ".user.id == \"$ID1\""

# An identity wins over the e-mail: the Google account changed its e-mail, it is still the same customer.
flow "changed-$SUF@harness.test" true "sub-$SUF-1"
api_as "" POST /api/v1/storefront/auth/exchange "$(jq -nc --arg c "$(code_of "$CB_LOCATION")" --arg b "$BINDING" '{login_code:$c,binding:$b}')"; note
expect_jq "a linked identity wins over the e-mail" ".user.id == \"$ID1\""

# Pre-hijack: someone registered an address with a password (no e-mail check). When the owner
# signs in with Google, the password and every session of that account must end.
mk_customer "pw-$SUF@harness.test" || exit 2
PW_TOKEN="$CUSTOMER_TOKEN"; PW_ID="$CUSTOMER_ID"; PW_PASSWORD="$CUSTOMER_PASSWORD"
api_as "$PW_TOKEN" GET /api/v1/storefront/auth/me
expect_status "before Google: the old password session works" 200
api_as "" POST /api/v1/storefront/auth/login "$(jq -nc --arg e "pw-$SUF@harness.test" --arg p "$PW_PASSWORD" '{email:$e,password:$p}')"
expect_status "before Google: the password sign-in works" 200
flow "pw-$SUF@harness.test" true "sub-$SUF-2"
api_as "" POST /api/v1/storefront/auth/exchange "$(jq -nc --arg c "$(code_of "$CB_LOCATION")" --arg b "$BINDING" '{login_code:$c,binding:$b}')"; note
expect_jq "a password customer with the same verified e-mail is linked, not duplicated" ".user.id == \"$PW_ID\""
expect_jq "Google sign-in works on the linked account" ".token | length > 20"
api_as "$PW_TOKEN" GET /api/v1/storefront/auth/me
expect_status "after linking: the old session is rejected" 401
api_as "" POST /api/v1/storefront/auth/login "$(jq -nc --arg e "pw-$SUF@harness.test" --arg p "$PW_PASSWORD" '{email:$e,password:$p}')"
expect_status "after linking: the old password no longer works" 401

# Unverified e-mail: refused, nothing linked or created.
flow "unverified-$SUF@harness.test" false "sub-$SUF-3"
case "$CB_LOCATION" in *social_login_error=email_not_verified*) pass "unverified e-mail is refused with a clear code" ;; *) fail "unverified e-mail: ${CB_LOCATION:0:120}" ;; esac
[ -z "$(code_of "$CB_LOCATION")" ] && pass "no login code for an unverified e-mail" || fail "login code issued for an unverified e-mail"
api GET "/api/v1/admin/customers?search=unverified-$SUF"
expect_jq "no customer was created for the unverified e-mail" '(.items | length) == 0'
flow "pw-$SUF@harness.test" false "sub-$SUF-4"
case "$CB_LOCATION" in *social_login_error=*) pass "an unverified e-mail does not link to an existing account" ;; *) fail "unverified e-mail linked: ${CB_LOCATION:0:120}" ;; esac

# Wrong nonce from the provider: refused.
oidc '{"nonce":"bad"}'
api_as "" GET "$START?binding=$BINDING&return_to=$RETURN_TO"
auth="$(jqb .authorization_url)"
to_cb="$(curl -sS -m 20 -o /dev/null -w '%{redirect_url}' "$auth")"
out="$(curl -sS -m 30 -o /dev/null -w '%{redirect_url}' "$BASE_URL${to_cb#"$STORE_ORIGIN"}")"
case "$out" in *social_login_error=login_failed*) pass "an id_token with the wrong nonce is refused" ;; *) fail "bad nonce: ${out:0:120}" ;; esac
oidc '{"nonce":"ok"}'

# A login code expires after a minute.
flow "$NEW_EMAIL" true "sub-$SUF-1"
EXPIRING="$(code_of "$CB_LOCATION")"
sleep 62
api_as "" POST /api/v1/storefront/auth/exchange "$(jq -nc --arg c "$EXPIRING" --arg b "$BINDING" '{login_code:$c,binding:$b}')"
expect_status "an expired login code is refused" 400

# A blocked customer is refused like the other sign-ins.
mk_customer "blocked-$SUF@harness.test" || exit 2
BLOCKED_ID="$CUSTOMER_ID"
api PATCH "/api/v1/admin/customers/$BLOCKED_ID/toggle" '{"is_active":false}'
expect_status "the customer is blocked in the Admin" 200
flow "blocked-$SUF@harness.test" true "sub-$SUF-5"
case "$CB_LOCATION" in *social_login_error=login_failed*) pass "a blocked customer is refused" ;; *) fail "blocked customer: ${CB_LOCATION:0:120}" ;; esac
[ -z "$(code_of "$CB_LOCATION")" ] && pass "no login code for a blocked customer" || fail "login code issued for a blocked customer"

# state: bad, unknown, and single use.
api_as "" GET "$CALLBACK_PATH?code=abc&state=not-a-real-state"
expect_status "an unknown state is refused" 400
api_as "" GET "$CALLBACK_PATH?code=abc"
expect_status "a callback without state is refused" 400
api_as "" GET "$START?binding=$BINDING&return_to=$RETURN_TO"
auth="$(jqb .authorization_url)"
to_cb="$(curl -sS -m 20 -o /dev/null -w '%{redirect_url}' "$auth")"
curl -sS -m 30 -o /dev/null "$BASE_URL${to_cb#"$STORE_ORIGIN"}"
api_as "" GET "${to_cb#"$STORE_ORIGIN"}"
expect_status "a state cannot be used twice" 400
api_as "" GET "$START?binding=$BINDING&return_to=$RETURN_TO"
STATE="$(jqb .authorization_url | sed -n 's/.*[?&]state=\([^&]*\).*/\1/p')"
out="$(curl -sS -m 30 -o /dev/null -w '%{http_code} %{redirect_url}' "$BASE_URL$CALLBACK_PATH?error=access_denied&state=$STATE")"
case "$out" in "302 $RETURN_TO"*social_login_error=denied*) pass "the provider's refusal sends the customer back with an error" ;; *) fail "denied: ${out:0:120}" ;; esac

# With it off, the button disappears and start is refused; the e-mail sign-in is not touched.
api PUT "$ADMIN" "$(jq -nc --arg c "$CLIENT_ID" '{enabled:false,client_id:$c}')"; note
api_as "" GET /api/v1/storefront/settings; note
expect_jq "off: no button" '.social_logins == []'
api_as "" GET "$START?binding=$BINDING&return_to=$RETURN_TO"
expect_status "off: start is refused" 400

# The secret is in no response and not in the core log.
if grep -qF -- "$SECRET_VALUE" "$SEEN"; then fail "the client secret appeared in an API response"; else pass "the client secret appears in no API response"; fi
if [ -f "$HARNESS_DIR/core.log" ] && grep -qF -- "$SECRET_VALUE" "$HARNESS_DIR/core.log"; then fail "the client secret appeared in the core log"; else pass "the client secret is not in the core log"; fi
rm -f "$SEEN"
finish
