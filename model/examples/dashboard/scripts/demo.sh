#!/usr/bin/env bash
# Run the dashboard against a private, persistent PostgreSQL cluster.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$PWD/node_modules/.bin:$(pg_config --bindir):$PATH"
base="${XDG_DATA_HOME:-$HOME/.local/share}/organon/dashboard"
mkdir -p -m 700 "$base"
export PGDATA="$base/data" PGHOST="$base" PGPORT=5432 PGUSER="$(id -un)"
export DATABASE_URL="postgresql://$PGUSER@localhost/dashboard_v4?host=$PGHOST"

if [[ ! -f "$PGDATA/PG_VERSION" ]]; then
  initdb --auth-local=peer --auth-host=reject --encoding=UTF8 --no-locale
fi
if ! pg_ctl status >/dev/null; then
  pg_ctl -l "$base/postgres.log" -o "-c listen_addresses='' -k '$PGHOST'" -w start
  trap 'pg_ctl -m fast -w stop' EXIT
fi

if [[ $(psql -X -d postgres -Atc "SELECT count(*) FROM pg_database WHERE datname='dashboard_v4'") == 0 ]]; then
  createdb dashboard_v4
fi
prisma generate --no-hints
prisma migrate deploy

# Only import the three example data sections, never the dump's DDL or users.
if [[ ! -f "$base/seeded" ]]; then
  awk '/^COPY public\."(Customer|Invoice|Revenue)" /,/^\\\.$/' ../../prisma/backups/seed_data.sql |
    psql -X -v ON_ERROR_STOP=1 --single-transaction -d dashboard_v4 -f -
  touch "$base/seeded"
fi

# Fictional contacts belong only to the local demo, never to the migration.
if [[ ! -f "$base/contacts-seeded" ]]; then
  psql -X -v ON_ERROR_STOP=1 -d dashboard_v4 <<'SQL'
INSERT INTO "Contact" (id, name, email, address, "updatedAt") VALUES
  (gen_random_uuid(), 'Ada Bell', 'ada@example.org', E'12 Cedar Lane\nPortland, OR', now()),
  (gen_random_uuid(), 'Mira Sen', 'mira@example.org', E'84 Orchard Way\nSeattle, WA', now()),
  (gen_random_uuid(), 'Theo Park', 'theo@example.org', '', now())
ON CONFLICT (email) DO NOTHING;
SQL
  touch "$base/contacts-seeded"
fi

if [[ ${1:-} == --dev ]]; then
  next dev --webpack --hostname 127.0.0.1
else
  next build --webpack
  next start --hostname 127.0.0.1
fi
