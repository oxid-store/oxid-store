#!/usr/bin/env bash
# Opens a backup of a store on your own machine, in containers of its own.
#
#   scripts/restore-local.sh ~/Downloads/oxidstore-....tar.gz.age     restore and start
#   scripts/restore-local.sh --remove                                 delete the local copy
#
# The copy starts with plugins, webhooks, e-mail and social login off, so it cannot e-mail or
# charge anyone. PORT (default 5160) and OXIDSTORE_IMAGE can be changed through the environment.
set -euo pipefail

NAME=oxidstore_local
PORT="${PORT:-5160}"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/core/Cargo.toml" | head -1)"
IMAGE="${OXIDSTORE_IMAGE:-ghcr.io/oxid-store/oxid-store:$version}"

remove() {
  docker rm -f "$NAME" "${NAME}_postgres" >/dev/null 2>&1 || true
  docker volume rm "${NAME}_pgdata" "${NAME}_storage" >/dev/null 2>&1 || true
  docker network rm "$NAME" >/dev/null 2>&1 || true
}

if [ "${1:-}" = --remove ]; then remove; echo "Local copy removed."; exit 0; fi

file="${1:-}"
[ -f "$file" ] || { echo "usage: scripts/restore-local.sh <backup.tar.gz.age> | --remove" >&2; exit 2; }
file="$(cd "$(dirname "$file")" && pwd)/$(basename "$file")"
if docker inspect "${NAME}_postgres" >/dev/null 2>&1; then
  echo "There is already a local copy. Remove it first: scripts/restore-local.sh --remove" >&2
  exit 1
fi

if [ -z "${BACKUP_PASSWORD:-}" ]; then read -rsp "Backup password: " BACKUP_PASSWORD; echo; fi
export BACKUP_PASSWORD

# A half-made copy is useless, so a failure removes it.
trap 'rc=$?; [ "$rc" -eq 0 ] || remove' EXIT

# Secrets of this copy only. Set ENCRYPTION_KEY yourself to use the original store's key.
random() { head -c 4000 /dev/urandom | LC_ALL=C tr -dc 'a-z0-9' | cut -c1-32; }
export POSTGRES_PASSWORD; POSTGRES_PASSWORD="$(random)"
export DATABASE_URL="postgres://oxidstore:$POSTGRES_PASSWORD@${NAME}_postgres:5432/oxidstore"
export JWT_SECRET; JWT_SECRET="$(random)"
export ENCRYPTION_KEY="${ENCRYPTION_KEY:-$(random)}"

docker network create "$NAME" >/dev/null
docker run -d --name "${NAME}_postgres" --network "$NAME" -v "${NAME}_pgdata:/var/lib/postgresql/data" \
  -e POSTGRES_USER=oxidstore -e POSTGRES_DB=oxidstore -e POSTGRES_PASSWORD postgres:17-alpine >/dev/null
# Over TCP: during its first start Postgres answers on the socket before it is really ready.
for _ in $(seq 60); do
  docker exec "${NAME}_postgres" pg_isready -h 127.0.0.1 -U oxidstore >/dev/null 2>&1 && break
  sleep 1
done

docker run --rm --network "$NAME" -v "${NAME}_storage:/data/storage" -v "$file:/tmp/backup.tar.gz.age:ro" \
  -e DATABASE_URL -e BACKUP_PASSWORD "$IMAGE" restore /tmp/backup.tar.gz.age --local

docker run -d --name "$NAME" --network "$NAME" -p "127.0.0.1:$PORT:5150" -v "${NAME}_storage:/data/storage" \
  -e DATABASE_URL -e JWT_SECRET -e ENCRYPTION_KEY -e ADMIN_LOGIN_CODE=off \
  -e APP_HOST="http://localhost:$PORT" "$IMAGE" >/dev/null
for _ in $(seq 60); do
  curl -sf -m 2 "http://127.0.0.1:$PORT/_health" >/dev/null 2>&1 && { up=1; break; }
  sleep 1
done
[ "${up:-}" = 1 ] || { echo "The store did not start:" >&2; docker logs --tail 20 "$NAME" >&2; exit 1; }

echo
echo "Store:  http://localhost:$PORT"
echo "Admin:  http://localhost:$PORT/admin  (same e-mail and password as the original)"
echo "Remove: scripts/restore-local.sh --remove"
