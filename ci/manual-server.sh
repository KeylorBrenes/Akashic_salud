#!/usr/bin/env bash
# Starts servidor for the manual test and the demo, with a database of its own (AES_API_CMD in .claude/aes.env).
#
# with-servers.sh runs it and gives the port in SALUD_BIND. It creates the database, runs the service on it,
# and drops it when the service stops. with-servers.sh allows one second for that: a database it could not
# drop is dropped by a later run, once it is older than any demo (three hours).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

binary="${CARGO_TARGET_DIR:-target}/debug/servidor"
[[ -x "$binary" ]] || { echo "Falta $binary. Compila primero: cargo build --workspace --locked" >&2; exit 1; }

bash ci/postgres.sh
sql() { docker exec akashic-salud-postgres psql -qAt -v ON_ERROR_STOP=1 -U salud -d postgres -c "$1"; }

now=$(date +%s)
for old in $(sql "SELECT datname FROM pg_database WHERE datname ~ '^manual_[0-9]+_[0-9]+\$'"); do
  created=${old#manual_}
  if ((now - ${created%_*} > 10800)); then sql "DROP DATABASE IF EXISTS $old WITH (FORCE)"; fi
done

database="manual_${now}_$$"
sql "CREATE DATABASE $database"
trap 'sql "DROP DATABASE IF EXISTS $database WITH (FORCE)"' EXIT

DATABASE_URL="postgres://salud:salud@127.0.0.1:55433/$database" "$binary" &
server=$!
trap 'kill -TERM "$server" 2> /dev/null || true' TERM INT
# A signal interrupts wait: the loop waits again until the service has really stopped.
status=0
while kill -0 "$server" 2> /dev/null; do
  status=0
  wait "$server" || status=$?
done
exit "$status"
