#!/usr/bin/env bash
# Upgrade test: what an owner does when they change the version and run `docker compose up`.
#
# 1. Starts the previous release (its published image) on a new database, with data: the harness
#    sample data, a customer and an order.
# 2. Stops it and starts the core built from this checkout on the same database and storage folder
#    (migrations run on start).
# 3. Checks that everything the old version showed is still there with the same values, that the
#    admin and the customer sign in with the same passwords, and that a new order can be placed.
#
#   scripts/upgrade-test.sh                 previous release = the newest git tag
#   OLD_VERSION=0.0.22-beta scripts/upgrade-test.sh
#   UPGRADE_SKIP_BUILD=1 ...                use the binary already built
#
# Needs the same as the harness (docker, the dev Postgres container, cargo, curl, jq, python3) and
# network access to pull the old image. Nothing here touches the dev database: it uses its own
# `upgrade_<random>` database and removes it at the end.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=harness/lib.sh
. "$HERE/harness/lib.sh"

for tool in docker python3; do
  command -v "$tool" >/dev/null || { echo "upgrade-test: '$tool' is required" >&2; exit 2; }
done
docker inspect -f '{{.State.Running}}' "$PG_CONTAINER" 2>/dev/null | grep -q true \
  || { echo "upgrade-test: container $PG_CONTAINER is not running (docker compose -f docker-compose.dev.yml up -d postgres)" >&2; exit 2; }

OLD_VERSION="${OLD_VERSION:-$(git -C "$HARNESS_ROOT" tag --list 'v*' --sort=-v:refname | head -1 | sed 's/^v//')}"
[ -n "$OLD_VERSION" ] || { echo "upgrade-test: no previous release found (set OLD_VERSION)" >&2; exit 2; }
IMAGE="ghcr.io/oxid-store/oxid-store:$OLD_VERSION"
NEW_VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$HARNESS_ROOT/core/Cargo.toml" | head -1)"

BIN="$HARNESS_ROOT/core/target/debug/oxidstore-cli"
if [ "${UPGRADE_SKIP_BUILD:-0}" != 1 ]; then
  for d in admin storefront; do
    [ -e "$HARNESS_ROOT/$d/dist" ] || { echo "upgrade-test: $d/dist is missing (the core embeds it; build it first)" >&2; exit 2; }
  done
  echo "building the core (cargo build) ..."
  (cd "$HARNESS_ROOT/core" && cargo build --locked --bin oxidstore-cli 2>&1 | tail -n 3)
fi
[ -x "$BIN" ] || { echo "upgrade-test: $BIN not found" >&2; exit 2; }

echo "pulling $IMAGE ..."
docker pull -q "$IMAGE" >/dev/null || { echo "upgrade-test: could not pull $IMAGE" >&2; exit 2; }

DIR="$(mktemp -d "${TMPDIR:-/tmp}/oxid-upgrade.XXXXXXXX")"
chmod 700 "$DIR"
mkdir -p "$DIR/storage"
DB="upgrade_$(rand 10)"
PORT="$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')"
ADMIN_EMAIL="admin-$(rand 5)@upgrade.test"
ADMIN_PASSWORD="Pw-$(rand 20)"
JWT_SECRET="$(head -c 32 /dev/urandom | base64 -w0)"
ENCRYPTION_KEY="$(rand 32)"
CONTAINER="oxid_upgrade_old_$(rand 6)"
NEW_PID=""

pg() { docker exec -i "$PG_CONTAINER" sh -c 'PGPASSWORD="$POSTGRES_PASSWORD" psql -v ON_ERROR_STOP=1 -q -U "$POSTGRES_USER" -d postgres'; }
PG_HOST_PORT="$(docker port "$PG_CONTAINER" 5432/tcp | head -1 | sed 's/.*://')"
[ -n "$PG_HOST_PORT" ] || { echo "upgrade-test: $PG_CONTAINER does not publish port 5432" >&2; exit 2; }
PG_URL_USERPASS="$(docker exec "$PG_CONTAINER" sh -c 'printf "%s\n%s" "$POSTGRES_USER" "$POSTGRES_PASSWORD"' | jq -sRr 'split("\n") | map(@uri) | join(":")')"
DATABASE_URL="postgres://$PG_URL_USERPASS@127.0.0.1:$PG_HOST_PORT/$DB"

cleanup() {
  docker rm -f "$CONTAINER" >/dev/null 2>&1 || true
  if [ -n "$NEW_PID" ] && [ -r "/proc/$NEW_PID/cmdline" ] && tr '\0' ' ' < "/proc/$NEW_PID/cmdline" | grep -q 'oxidstore-cli'; then
    kill "$NEW_PID" 2>/dev/null
    for _ in $(seq 1 20); do kill -0 "$NEW_PID" 2>/dev/null || break; sleep 0.5; done
    kill -9 "$NEW_PID" 2>/dev/null || true
  fi
  echo "DROP DATABASE IF EXISTS $DB WITH (FORCE);" | pg >/dev/null 2>&1 || true
  case "$DIR" in */oxid-upgrade.*) rm -rf "${DIR:?}" ;; esac
}
trap cleanup EXIT

echo "CREATE DATABASE $DB;" | pg || { echo "upgrade-test: could not create the database" >&2; exit 2; }

# The state file the harness helpers read (api, admin_login, seed.sh, mk_cart ...).
(umask 077; cat > "$DIR/env" <<ENV
HARNESS_DIR='$DIR'
DB_NAME='$DB'
PORT='$PORT'
BASE_URL='http://127.0.0.1:$PORT'
ADMIN_EMAIL='$ADMIN_EMAIL'
ADMIN_PASSWORD='$ADMIN_PASSWORD'
ENV_NAME='production'
ENV
)
export HARNESS_ENV_FILE="$DIR/env"
harness_load

# The settings of a real stack: production mode, mock payment allowed so an order can be placed.
COMMON_ENV=(LOCO_ENV=production APP_PORT="$PORT" DATABASE_URL="$DATABASE_URL" JWT_SECRET="$JWT_SECRET"
  ENCRYPTION_KEY="$ENCRYPTION_KEY" ADMIN_LOGIN_CODE=off ENABLE_MOCK_PAYMENTS=true LOG_TO_FILE=false
  RATE_LIMIT_CART=100 RATE_LIMIT_CHECKOUT=100 RUST_LOG=info)

wait_health() {
  local who="$1"
  for _ in $(seq 1 120); do
    curl -sf -m 2 "$BASE_URL/_health" >/dev/null 2>&1 && return 0
    sleep 1
  done
  echo "upgrade-test: $who did not answer /_health in 120s" >&2
  return 1
}

total=0; bad=0
check() { total=$((total + 1)); if [ "$1" = ok ]; then echo "PASS: $2"; else bad=$((bad + 1)); echo "FAIL: $2"; fi; }

# ---- 1. the old version, with data --------------------------------------------------------------
echo "starting $OLD_VERSION (the previous release) on port $PORT ..."
docker_env=(); for kv in "${COMMON_ENV[@]}"; do docker_env+=(-e "$kv"); done
docker run -d --name "$CONTAINER" --network host --user "$(id -u):$(id -g)" \
  -v "$DIR/storage:/data/storage" "${docker_env[@]}" "$IMAGE" >/dev/null \
  || { echo "upgrade-test: could not start the old image" >&2; exit 1; }
wait_health "the old version" || { docker logs --tail 20 "$CONTAINER" >&2; exit 1; }
docker exec "$CONTAINER" /app/oxidstore task create_admin "email:$ADMIN_EMAIL" "password:$ADMIN_PASSWORD" name:Upgrade >/dev/null 2>&1 \
  || { echo "upgrade-test: create_admin failed on the old version" >&2; exit 1; }

bash "$HERE/harness/seed.sh" >"$DIR/seed.log" 2>&1 || { echo "upgrade-test: seed failed:" >&2; tail -n 10 "$DIR/seed.log" >&2; exit 1; }
admin_login || exit 1

# An order: a customer, a cart, a checkout with the mock Pix, then the order moves along.
api GET "/api/v1/storefront/products?per_page=50"
VARIANT="$(jqb '[.items[] | .variants[]? | select(.price_cents > 0)] | .[0].id // empty')"
[ -n "$VARIANT" ] || { echo "upgrade-test: no variant to buy (HTTP $STATUS)" >&2; exit 1; }
mk_customer "buyer-$(rand 5)@upgrade.test" || exit 1
OLD_CUSTOMER_EMAIL="$CUSTOMER_EMAIL"; OLD_CUSTOMER_PASSWORD="$CUSTOMER_PASSWORD"
mk_cart "$VARIANT" 2 "$CUSTOMER_TOKEN" || exit 1
api_as "$CUSTOMER_TOKEN" POST /api/v1/storefront/checkout "$(checkout_body "$CART_ID" "$OLD_CUSTOMER_EMAIL")"
OLD_ORDER_ID="$(jqb '.id // empty')"
[ -n "$OLD_ORDER_ID" ] || { echo "upgrade-test: checkout failed on the old version: HTTP $STATUS $BODY" >&2; exit 1; }
api PATCH "/api/v1/admin/orders/$OLD_ORDER_ID/status" '{"status":"processing"}'
echo "data created on $OLD_VERSION: sample store, customer $OLD_CUSTOMER_EMAIL, order $OLD_ORDER_ID"

# What the Admin shows, as one JSON file per area.
ENDPOINTS=(products customers orders discounts collections)
snapshot() {
  local out="$1" name
  mkdir -p "$out"
  for name in "${ENDPOINTS[@]}"; do
    api GET "/api/v1/admin/$name?per_page=100"
    [ "$STATUS" = 200 ] || { echo "snapshot: GET admin/$name -> HTTP $STATUS" >&2; return 1; }
    printf '%s' "$BODY" | jq -S 'if type == "array" then . else (.items // .) end' > "$out/$name.json"
  done
  api GET /api/v1/admin/settings; [ "$STATUS" = 200 ] || return 1
  printf '%s' "$BODY" | jq -S . > "$out/settings.json"
  api_as "" GET "/api/v1/storefront/products?per_page=100"; [ "$STATUS" = 200 ] || return 1
  printf '%s' "$BODY" | jq -S 'if type == "array" then . else (.items // .) end' > "$out/storefront-products.json"
}
snapshot "$DIR/before" || { echo "upgrade-test: could not read the old version's data" >&2; exit 1; }
for name in "${ENDPOINTS[@]}"; do
  [ "$(jq 'length' "$DIR/before/$name.json")" -gt 0 ] || { echo "upgrade-test: the old version returned no $name; the test would prove nothing" >&2; exit 1; }
done

# ---- 2. swap to the new version -----------------------------------------------------------------
docker stop "$CONTAINER" >/dev/null && docker rm "$CONTAINER" >/dev/null
echo "starting $NEW_VERSION (this checkout) on the same database and storage ..."
(
  cd "$HARNESS_ROOT/core" || exit 1
  if ! command -v pg_dump >/dev/null; then export PG_DUMP="$HERE/harness/pg-tools/pg_dump" PG_RESTORE="$HERE/harness/pg-tools/pg_restore"; fi
  exec setsid env "${COMMON_ENV[@]}" STORAGE_PATH="$DIR/storage" "$BIN" start
) > "$DIR/new.log" 2>&1 < /dev/null &
NEW_PID=$!
wait_health "the new version" || { tail -n 30 "$DIR/new.log" >&2; exit 1; }
check ok "the new version starts on the old version's database (migrations ran)"
if grep -qi 'panicked\|migration.*fail' "$DIR/new.log"; then check bad "no panic or failed migration in the log"; else check ok "no panic or failed migration in the log"; fi

# ---- 3. what must still be true -----------------------------------------------------------------
rm -f "$DIR/admin_token"   # sign in again, so the password is checked too
if admin_login; then check ok "the admin signs in with the same password"; else check bad "the admin signs in with the same password"; fi
snapshot "$DIR/after" || check bad "the new version returns the data"

# Every value the old version showed must be the same; a field the new version adds is fine.
# updated_at may move when a migration touches a row, so it is ignored.
SUBSET='def strip: if type == "object" then del(.updated_at) | map_values(strip) elif type == "array" then map(strip) else . end;
  def has_all($old; $new):
    if ($old | type) == "object" then ($new | type) == "object" and ($old | to_entries | all(.[]; . as $e | ($new | has($e.key)) and has_all($e.value; $new[$e.key])))
    elif ($old | type) == "array" then ($new | type) == "array" and ($old | length) == ($new | length)
      and ([range(0; $old | length)] | all(.[]; . as $i | has_all($old[$i]; $new[$i])))
    else $old == $new end;
  def sorted: if type == "array" then sort_by(.id // .code // .email // tostring) | map(sorted) else . end;
  ($old[0] | strip | sorted) as $o | ($new[0] | strip | sorted) as $n | has_all($o; $n)'
for name in "${ENDPOINTS[@]}" settings storefront-products; do
  if [ -f "$DIR/after/$name.json" ] && jq -e --slurpfile old "$DIR/before/$name.json" --slurpfile new "$DIR/after/$name.json" -n "$SUBSET" >/dev/null 2>&1; then
    check ok "$name: every value from $OLD_VERSION is unchanged ($(jq 'if type=="array" then length else 1 end' "$DIR/before/$name.json") kept)"
  else
    check bad "$name: a value from $OLD_VERSION changed or went missing"
    diff <(jq -S . "$DIR/before/$name.json" 2>/dev/null) <(jq -S . "$DIR/after/$name.json" 2>/dev/null) | head -n 20 >&2
  fi
done

api_as "" POST /api/v1/storefront/auth/login "$(jq -nc --arg e "$OLD_CUSTOMER_EMAIL" --arg p "$OLD_CUSTOMER_PASSWORD" '{email:$e,password:$p}')"
if [ -n "$(jqb '.token // empty')" ]; then check ok "the customer signs in with the same password"; else check bad "the customer signs in with the same password (HTTP $STATUS)"; fi

# The new version still works as a store: a new order on the old data.
api GET "/api/v1/storefront/products?per_page=50"
VARIANT="$(jqb '[.items[] | .variants[]? | select(.price_cents > 0)] | .[0].id // empty')"
mk_cart "$VARIANT" 1 && api_as "" POST /api/v1/storefront/checkout "$(checkout_body "$CART_ID" "after-$(rand 5)@upgrade.test")"
if [ -n "$(jqb '.id // empty')" ]; then check ok "a new order is placed on the upgraded store"; else check bad "a new order is placed on the upgraded store (HTTP $STATUS)"; fi

# A backup of the upgraded store opens, which is the point of keeping the old data safe.
api PUT /api/v1/admin/backups/settings "$(jq -nc --arg p "Pw-$(rand 16)" '{enabled:false,hour_utc:6,keep:7,password:$p}')"
api POST /api/v1/admin/backups
if [ "${STATUS:0:1}" = 2 ]; then check ok "a backup of the upgraded store is made"; else check bad "a backup of the upgraded store is made (HTTP $STATUS)"; fi

echo "----"
echo "upgrade $OLD_VERSION -> $NEW_VERSION: $((total - bad)) of $total checks passed"
[ "$bad" -eq 0 ] || exit 1
