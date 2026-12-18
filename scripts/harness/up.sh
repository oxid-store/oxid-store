#!/usr/bin/env bash
# Starts a throwaway store: a new database inside the dev Postgres container, the core built from
# this checkout on a free port, an isolated storage folder, one-run secrets and one admin.
# Nothing here touches the dev database. `down.sh` removes everything this script created.
#
#   scripts/harness/up.sh            build (if needed), start, wait for /_health
#   HARNESS_SKIP_BUILD=1 ...         use the binary already built
#   HARNESS_ENV=development ...      run the core in development mode (then the built-in pix-mock
#                                    payment exists). The default is production: a store with no plugin.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib.sh
. "$HERE/lib.sh"

command -v docker >/dev/null || { echo "up.sh: docker is required (it hosts Postgres)" >&2; exit 2; }
command -v python3 >/dev/null || { echo "up.sh: python3 is required" >&2; exit 2; }
docker inspect -f '{{.State.Running}}' "$PG_CONTAINER" 2>/dev/null | grep -q true \
  || { echo "up.sh: container $PG_CONTAINER is not running (docker compose -f docker-compose.dev.yml up -d postgres)" >&2; exit 2; }

if [ -f "$HARNESS_POINTER" ] && [ -f "$(cat "$HARNESS_POINTER")/env" ]; then
  echo "up.sh: a harness is already up ($(cat "$HARNESS_POINTER")). Run down.sh first." >&2
  exit 1
fi

# The embedded SPAs: rust-embed needs admin/dist and storefront/dist to exist. In a worktree, link
# them from the main checkout when missing. Build output never goes into those folders.
for d in admin storefront; do
  if [ ! -e "$HARNESS_ROOT/$d/dist" ]; then
    main="$(git -C "$HARNESS_ROOT" worktree list --porcelain | sed -n 's/^worktree //p' | head -1)"
    if [ -d "$main/$d/dist" ]; then ln -s "$main/$d/dist" "$HARNESS_ROOT/$d/dist"; echo "linked $d/dist from $main"
    else echo "up.sh: $d/dist is missing (build it: see docs/CONTRIBUTING_GUIDE.md)" >&2; exit 2; fi
  fi
done

BIN="$HARNESS_ROOT/core/target/debug/oxidstore-cli"
if [ "${HARNESS_SKIP_BUILD:-0}" != 1 ]; then
  echo "building the core (cargo build) ..."
  (cd "$HARNESS_ROOT/core" && cargo build --bin oxidstore-cli 2>&1 | tail -n 3)
fi
[ -x "$BIN" ] || { echo "up.sh: $BIN not found" >&2; exit 2; }

mkdir -p "$HARNESS_BUILD"
DIR="$(mktemp -d "${TMPDIR:-/tmp}/oxid-harness.XXXXXXXX")"
chmod 700 "$DIR"
DB="harness_$(rand 10)"
PORT="$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')"
ADMIN_EMAIL="admin-$(rand 5)@harness.test"
ADMIN_PASSWORD="Pw-$(rand 20)"
JWT_SECRET="$(head -c 32 /dev/urandom | base64 -w0)"
ENCRYPTION_KEY="$(rand 32)"
ENV_NAME="${HARNESS_ENV:-production}"
mkdir -p "$DIR/storage"

# The database is created with psql inside the container, using the container's own variables:
# the password is never typed or printed here.
pg() { docker exec -i "$PG_CONTAINER" sh -c 'PGPASSWORD="$POSTGRES_PASSWORD" psql -v ON_ERROR_STOP=1 -q -U "$POSTGRES_USER" -d postgres' ; }
echo "CREATE DATABASE $DB;" | pg
PG_HOST_PORT="$(docker port "$PG_CONTAINER" 5432/tcp | head -1 | sed 's/.*://')"
[ -n "$PG_HOST_PORT" ] || { echo "up.sh: $PG_CONTAINER does not publish port 5432" >&2; echo "DROP DATABASE $DB;" | pg; rm -rf "$DIR"; exit 2; }
PG_URL_USERPASS="$(docker exec "$PG_CONTAINER" sh -c 'printf "%s\n%s" "$POSTGRES_USER" "$POSTGRES_PASSWORD"' | jq -sRr 'split("\n") | map(@uri) | join(":")')"

# What a later down.sh needs. Written before the core starts, so a failed start is still cleaned.
(umask 077; cat > "$DIR/env" <<ENV
HARNESS_DIR='$DIR'
DB_NAME='$DB'
PORT='$PORT'
BASE_URL='http://127.0.0.1:$PORT'
ADMIN_EMAIL='$ADMIN_EMAIL'
ADMIN_PASSWORD='$ADMIN_PASSWORD'
ENV_NAME='$ENV_NAME'
ENV
)
echo "$DIR" > "$HARNESS_POINTER"
# Any failure from here on removes what was created.
trap 'rc=$?; if [ "$rc" -ne 0 ]; then echo "up.sh failed: cleaning up" >&2; "$HERE/down.sh" >/dev/null 2>&1; fi' EXIT

core_env() {
  env LOCO_ENV="$ENV_NAME" APP_PORT="$PORT" STORAGE_PATH="$DIR/storage" LOG_TO_FILE=false \
    DATABASE_URL="postgres://$PG_URL_USERPASS@127.0.0.1:$PG_HOST_PORT/$DB" \
    JWT_SECRET="$JWT_SECRET" ENCRYPTION_KEY="$ENCRYPTION_KEY" ADMIN_LOGIN_CODE=off \
    RUST_LOG="${RUST_LOG:-info}" "$@"
}

# A fake OpenID Connect provider (for the social-login scenario). Only outside production: the core
# ignores SOCIAL_LOGIN_TEST_OIDC_URL there, so in the default mode there is nothing to start.
OIDC_URL=""
if [ "$ENV_NAME" != production ]; then
  command -v openssl >/dev/null || { echo "up.sh: openssl is required for the fake OIDC provider" >&2; exit 2; }
  OIDC_PORT="$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')"
  OIDC_URL="http://127.0.0.1:$OIDC_PORT"
  ( exec setsid python3 "$HERE/fake-oidc/server.py" --port "$OIDC_PORT" --dir "$DIR" ) > "$DIR/oidc.log" 2>&1 < /dev/null &
  echo "$!" > "$DIR/oidc.pid"
  echo "OIDC_URL='$OIDC_URL'" >> "$DIR/env"
  for _ in $(seq 1 30); do curl -sf -m 2 "$OIDC_URL/.well-known/openid-configuration" >/dev/null 2>&1 && break; sleep 0.5; done
  curl -sf -m 2 "$OIDC_URL/.well-known/openid-configuration" >/dev/null 2>&1 \
    || { echo "up.sh: the fake OIDC provider did not start. Log:" >&2; tail -n 10 "$DIR/oidc.log" >&2; exit 1; }
fi

# Backups call pg_dump and pg_restore. Without them on this machine, use the ones in the image.
if ! command -v pg_dump >/dev/null; then
  export PG_DUMP="$HERE/pg-tools/pg_dump" PG_RESTORE="$HERE/pg-tools/pg_restore"
fi

echo "starting the core on port $PORT ($ENV_NAME) ..."
cd "$HARNESS_ROOT/core"
# The subshell becomes the core (exec), so the recorded PID is the core's own PID.
( exec setsid env LOCO_ENV="$ENV_NAME" APP_PORT="$PORT" STORAGE_PATH="$DIR/storage" LOG_TO_FILE=false \
    DATABASE_URL="postgres://$PG_URL_USERPASS@127.0.0.1:$PG_HOST_PORT/$DB" \
    JWT_SECRET="$JWT_SECRET" ENCRYPTION_KEY="$ENCRYPTION_KEY" ADMIN_LOGIN_CODE=off \
    SOCIAL_LOGIN_TEST_OIDC_URL="$OIDC_URL" \
    RATE_LIMIT_CART=100 RATE_LIMIT_CHECKOUT=100 RATE_LIMIT_MCP=5000 \
    RUST_LOG="${RUST_LOG:-info}" "$BIN" start ) > "$DIR/core.log" 2>&1 < /dev/null &
echo "$!" > "$DIR/core.pid"

for _ in $(seq 1 120); do
  if curl -sf -m 2 "http://127.0.0.1:$PORT/_health" >/dev/null 2>&1; then UP=1; break; fi
  kill -0 "$(cat "$DIR/core.pid")" 2>/dev/null || { echo "up.sh: the core stopped. Last log lines:" >&2; tail -n 20 "$DIR/core.log" >&2; exit 1; }
  sleep 1
done
[ "${UP:-0}" = 1 ] || { echo "up.sh: /_health did not answer in 120s. Log: $DIR/core.log" >&2; exit 1; }

# The first admin, the way DEPLOY_GUIDE / CONTRIBUTING_GUIDE document it: the create_admin task.
core_env "$BIN" task create_admin "email:$ADMIN_EMAIL" "password:$ADMIN_PASSWORD" name:Harness > "$DIR/create_admin.log" 2>&1 \
  || { echo "up.sh: create_admin failed:" >&2; tail -n 10 "$DIR/create_admin.log" >&2; exit 1; }

echo "harness up: http://127.0.0.1:$PORT  (db $DB, state $DIR)"
echo "next: scripts/harness/seed.sh, scripts/harness/scenarios/run-all.sh, scripts/harness/down.sh"
