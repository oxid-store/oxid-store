#!/usr/bin/env bash
# The whole promise of a backup: fill a store, back it up, restore it into an empty database and
# an empty folder, start a store on the copy and find everything there. Also: wrong password, a
# database that already has data, a forged download link, and what --local turns off.
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/_init.sh"
core_has 'backup_settings' || skip_scenario "this checkout has no backups"

BIN="$HARNESS_ROOT/core/target/debug/oxidstore-cli"
WORK="$(mktemp -d)"
RDB="harness_restore_$(rand 8)"
CORE2=""
sql() { docker exec -i "$PG_CONTAINER" sh -c 'PGPASSWORD="$POSTGRES_PASSWORD" psql -v ON_ERROR_STOP=1 -qAt -U "$POSTGRES_USER" -d "$1"' _ "$1"; }
cleanup() {
  [ -n "$CORE2" ] && kill "$CORE2" 2>/dev/null
  echo "DROP DATABASE IF EXISTS $RDB WITH (FORCE);" | sql postgres
  rm -rf "$WORK"
}
trap cleanup EXIT

STORAGE="$HARNESS_DIR/storage"
mk_product "Backup probe $SUF" 1234 3 || { fail "could not create a product"; finish; }
mkdir -p "$STORAGE/media/probe" "$STORAGE/private/probe"
echo "image $SUF" > "$STORAGE/media/probe/a.txt"
echo "ebook $SUF" > "$STORAGE/private/probe/b.txt"
echo "INSERT INTO email_outbox (id, recipient, subject, body) VALUES (gen_random_uuid(), 'x@harness.test', 'pending $SUF', 'x');
      UPDATE email_outbox SET next_attempt_at = now() + interval '1 day';" | sql "$DB_NAME"

PASS_WORD="backup-$(rand 16)"
api PUT /api/v1/admin/backups/settings '{"enabled":false,"hour_utc":6,"keep":7,"password":"short"}'
expect_status "a short password is refused" 400
api PUT /api/v1/admin/backups/settings "{\"enabled\":false,\"hour_utc\":6,\"keep\":7,\"password\":\"$PASS_WORD\"}"
expect_status "the password is saved" 200
ok "the password is not returned" bash -c '! grep -q "$0" <<<"$1"' "$PASS_WORD" "$BODY"
api_as "" GET /api/v1/admin/backups
expect_status "listing needs a signed-in owner" 401

CORE_PID="$(cat "$HARNESS_DIR/core.pid")"
kb() { sed -n "s/^$1:[[:space:]]*\\([0-9]*\\) kB/\\1/p" "/proc/$CORE_PID/status"; }
echo 5 > "/proc/$CORE_PID/clear_refs" 2>/dev/null   # restart the peak-memory counter
BEFORE_KB="$(kb VmRSS)"
api POST /api/v1/admin/backups
expect_status "a backup starts" 202
for _ in $(seq 60); do
  api GET /api/v1/admin/backups
  [ "$(jqb '.running')" = false ] && break
  sleep 1
done
PEAK_KB="$(kb VmHWM)"
GROWTH_KB=$((PEAK_KB - BEFORE_KB))
echo "  (the store grew $((GROWTH_KB / 1024)) MiB at most while backing up)"
# The password cost once took 512 MiB or more and the kernel killed a store in a 512 MiB container.
[ "$GROWTH_KB" -lt 300000 ] && pass "a backup does not need much memory" || fail "the store grew $((GROWTH_KB / 1024)) MiB while backing up"
NAME="$(jqb '.files[0].name // empty')"
[ -n "$NAME" ] && pass "the backup file is listed" || { fail "no backup file: $BODY"; finish; }

api POST "/api/v1/admin/backups/$NAME/link"
URL="$(jqb '.url // empty')"
FILE="$WORK/$NAME"
curl -sf -o "$FILE" "$BASE_URL$URL" && pass "it downloads with the signed link" || fail "download failed"
code="$(curl -s -o /dev/null -w '%{http_code}' "$BASE_URL${URL%signature=*}signature=$(printf '0%.0s' {1..64})")"
[ "$code" = 403 ] && pass "a forged link is refused" || fail "a forged link answered $code"
[ "$(head -c 21 "$FILE")" = "age-encryption.org/v1" ] && pass "the file is encrypted" || fail "the file is not an age file"

echo "CREATE DATABASE $RDB;" | sql postgres
coreenv() { tr '\0' '\n' < "/proc/$CORE_PID/environ" | sed -n "s|^$1=||p"; }
RURL="$(coreenv DATABASE_URL | sed "s|/$DB_NAME\$|/$RDB|")"
command -v pg_dump >/dev/null || export PG_DUMP="$HARNESS_ROOT/scripts/harness/pg-tools/pg_dump" PG_RESTORE="$HARNESS_ROOT/scripts/harness/pg-tools/pg_restore"
restore() { # PASSWORD [flags...]
  local p="$1"; shift
  DATABASE_URL="$RURL" STORAGE_PATH="$WORK/storage" BACKUP_PASSWORD="$p" "$BIN" restore "$FILE" "$@" > "$WORK/restore.log" 2>&1
}

restore "not the password" && fail "a wrong password restored" || pass "a wrong password is refused"
[ "$(echo "SELECT to_regclass('users') IS NULL" | sql "$RDB")" = t ] && pass "and nothing was written" || fail "the database was touched"

restore "$PASS_WORD" && pass "restores into an empty database" || { fail "restore failed: $(tail -n 5 "$WORK/restore.log")"; finish; }
[ "$(echo "SELECT count(*) FROM products WHERE title = 'Backup probe $SUF'" | sql "$RDB")" = 1 ] && pass "the product is back" || fail "the product is missing"
[ "$(cat "$WORK/storage/media/probe/a.txt" 2>/dev/null)" = "image $SUF" ] && pass "the media file is back" || fail "the media file is missing"
[ "$(cat "$WORK/storage/private/probe/b.txt" 2>/dev/null)" = "ebook $SUF" ] && pass "the digital product file is back" || fail "the private file is missing"
[ ! -e "$WORK/storage/backups" ] && pass "backups are not inside backups" || fail "the backups folder was included"

restore "$PASS_WORD" && fail "it replaced a store without --force" || pass "a database with a store needs --force"
restore "$PASS_WORD" --force --local && pass "--force --local replaces it" || { fail "--local failed: $(tail -n 5 "$WORK/restore.log")"; finish; }
[ "$(echo "SELECT count(*) FROM email_outbox WHERE sent_at IS NULL" | sql "$RDB")" = 0 ] && pass "--local drops e-mails waiting to go out" || fail "pending e-mails survived --local"
[ "$(echo "SELECT count(*) FROM plugins WHERE is_active" | sql "$RDB")" = 0 ] && pass "--local leaves no plugin on" || fail "a plugin is on after --local"
[ "$(echo "SELECT count(*) FROM email_settings WHERE enabled" | sql "$RDB")" = 0 ] && pass "--local leaves e-mail off" || fail "e-mail is on after --local"

PORT2="$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')"
( cd "$HARNESS_ROOT/core" && exec env LOCO_ENV="$ENV_NAME" APP_PORT="$PORT2" STORAGE_PATH="$WORK/storage" LOG_TO_FILE=false \
    DATABASE_URL="$RURL" JWT_SECRET="$(coreenv JWT_SECRET)" ENCRYPTION_KEY="$(coreenv ENCRYPTION_KEY)" \
    ADMIN_LOGIN_CODE=off "$BIN" start ) > "$WORK/core2.log" 2>&1 &
CORE2=$!
for _ in $(seq 60); do curl -sf -m 2 "http://127.0.0.1:$PORT2/_health" >/dev/null 2>&1 && break; sleep 1; done
curl -sf -m 5 "http://127.0.0.1:$PORT2/api/v1/storefront/products/$PRODUCT_SLUG" | grep -q "Backup probe $SUF" \
  && pass "a store started on the copy sells the product" || fail "the restored store does not serve the product"
code="$(jq -nc --arg e "$ADMIN_EMAIL" --arg p "$ADMIN_PASSWORD" '{email:$e,password:$p}' | curl -s -o /dev/null -w '%{http_code}' -H 'Content-Type: application/json' --data @- "http://127.0.0.1:$PORT2/api/v1/admin/auth/login")"
[ "$code" = 200 ] && pass "the owner signs in to the copy with the same password" || fail "admin login on the copy answered $code"

api DELETE "/api/v1/admin/backups/$NAME"
expect_jq "the owner deletes the backup" '.files | length == 0'
finish
