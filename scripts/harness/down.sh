#!/usr/bin/env bash
# Stops only what up.sh started (by the recorded PID), drops the throwaway database and removes the
# temp folder. Safe to run twice.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=lib.sh
. "$HERE/lib.sh"

[ -f "$HARNESS_POINTER" ] || { echo "down.sh: nothing to stop"; exit 0; }
DIR="$(cat "$HARNESS_POINTER")"
case "$DIR" in */oxid-harness.*) ;; *) echo "down.sh: refusing odd state path '$DIR'" >&2; exit 1 ;; esac

DB_NAME=""
[ -f "$DIR/env" ] && . "$DIR/env"

if [ -f "$DIR/core.pid" ]; then
  PID="$(cat "$DIR/core.pid")"
  # Only a process that is still our core (guards against a reused PID).
  if [ -r "/proc/$PID/cmdline" ] && tr '\0' ' ' < "/proc/$PID/cmdline" | grep -q 'oxidstore-cli'; then
    kill "$PID" 2>/dev/null
    for _ in $(seq 1 20); do kill -0 "$PID" 2>/dev/null || break; sleep 0.5; done
    kill -0 "$PID" 2>/dev/null && kill -9 "$PID" 2>/dev/null
    echo "core stopped (pid $PID)"
  fi
fi

if [ -f "$DIR/oidc.pid" ]; then
  PID="$(cat "$DIR/oidc.pid")"
  if [ -r "/proc/$PID/cmdline" ] && tr '\0' ' ' < "/proc/$PID/cmdline" | grep -q 'fake-oidc'; then
    kill "$PID" 2>/dev/null
    for _ in $(seq 1 20); do kill -0 "$PID" 2>/dev/null || break; sleep 0.5; done
    kill -0 "$PID" 2>/dev/null && kill -9 "$PID" 2>/dev/null
    echo "fake OIDC provider stopped (pid $PID)"
  fi
fi

case "$DB_NAME" in
  harness_*)
    # Only a database whose name starts with harness_ is ever dropped, never the dev one.
    echo "DROP DATABASE IF EXISTS $DB_NAME WITH (FORCE);" | docker exec -i "$PG_CONTAINER" sh -c \
      'PGPASSWORD="$POSTGRES_PASSWORD" psql -v ON_ERROR_STOP=1 -q -U "$POSTGRES_USER" -d postgres' \
      && echo "database $DB_NAME dropped" ;;
esac

rm -rf "$DIR" && echo "removed $DIR"
rm -f "$HARNESS_POINTER"
