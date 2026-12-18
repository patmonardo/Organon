#!/usr/bin/env bash
# PostgreSQL only listens on this user's private Unix socket.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$PWD/node_modules/.bin:$(pg_config --bindir):$PATH"
case "${1:-}" in
  demo) base="${XDG_DATA_HOME:-$HOME/.local/share}/organon/business-forms"
        mkdir -p -m 700 "$base" ;;
  test) base=$(mktemp -d /tmp/organon-business-XXXXXXXX) ;;
  *) echo "Usage: $0 demo|test" >&2; exit 2 ;;
esac
export PGDATA="$base/data" PGHOST="$base" PGUSER="$(id -un)" PGPORT=5432
export DATABASE_URL="postgresql://$PGUSER@localhost/business_forms?host=$PGHOST"
started=false
cleanup() {
  if "$started"; then pg_ctl -m fast -w stop; fi
  if [[ "$1" == test ]]; then rm -rf -- "$base"; fi
}
trap 'cleanup "$1"' EXIT

if [[ ! -f "$PGDATA/PG_VERSION" ]]; then
  initdb --auth-local=peer --auth-host=reject --encoding=UTF8 --no-locale > "$base/init.log"
fi
if ! pg_ctl status >/dev/null; then
  pg_ctl -l "$base/postgres.log" -o "-c listen_addresses='' -k '$PGHOST'" -w start
  started=true
fi
if [[ $(psql -X -d postgres -Atc "SELECT count(*) FROM pg_database WHERE datname='business_forms'") == 0 ]]; then
  createdb business_forms
fi
prisma generate --no-hints
prisma migrate deploy
if [[ "$1" == test ]]; then
  MVC_TEST_DATABASE="$DATABASE_URL" vitest run
else
  if [[ ! -f "$base/seeded" ]]; then
    psql -X -d business_forms -v ON_ERROR_STOP=1 -f prisma/demo.sql
    touch "$base/seeded"
  fi
  next dev --webpack --hostname 127.0.0.1 --port "${PORT:-3010}"
fi
