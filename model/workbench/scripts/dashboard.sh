#!/usr/bin/env bash
# Launch Next.js once with the selected local services.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$PWD/node_modules/.bin:$PATH"

usage() {
  cat <<'HELP'
pnpm demo [--dev | --production]                PostgreSQL, production by default
pnpm workbench [--demo] [--dev | --production]  Kernel and Jobs, development by default
  --demo adds the private PostgreSQL demo to the Workbench.
HELP
}

service=${1:-}
case "$service" in
  demo)      database=yes; default_mode=--production ;;
  workbench) database=no;  default_mode=--dev ;;
  -h|--help) usage; exit ;;
  *) usage >&2; exit 2 ;;
esac
shift
mode=
for option in "$@"; do
  case "$option" in
    -h|--help) usage; exit ;;
    --demo)
      [[ $database == no ]] || { usage >&2; exit 2; }
      database=yes ;;
    --dev|--production)
      [[ -z $mode ]] || { usage >&2; exit 2; }
      mode=$option ;;
    *) echo "Unknown option $option" >&2; usage >&2; exit 2 ;;
  esac
done

server=
runtime=
started_postgres=no
cleanup() {
  if [[ -n $server ]]; then
    kill "$server" 2>/dev/null || true
    wait "$server" 2>/dev/null || true
  fi
  if [[ -n $runtime ]]; then
    rm -f "$runtime/tasks.sock"
    rmdir "$runtime"
  fi
  if [[ $started_postgres == yes ]]; then
    pg_ctl -m fast -w stop
  fi
}
trap cleanup EXIT

start_kernel() {
  local root target
  root="$(cd ../.. && pwd)"
  target=${CARGO_TARGET_DIR:-target}
  [[ $target == /* ]] || target="$root/$target"
  export ORGANON_APP_PORT="${ORGANON_APP_PORT:-8080}"
  export ORGANON_APP_TOKEN="${ORGANON_APP_TOKEN:-$(node -p 'crypto.randomUUID()')}"
  export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
  (cd "$root" && cargo build --locked -j 3 -p gds --features rest --bin applications_http)

  runtime="$(mktemp -d)"
  export ORGANON_TASK_SOCKET="$runtime/tasks.sock"
  "$target/debug/applications_http" "$ORGANON_APP_PORT" &
  server=$!
  # Wait for this child to open its own monitor before starting the Dashboard.
  for _ in {1..100}; do
    kill -0 "$server" 2>/dev/null || { wait "$server"; return 1; }
    if [[ -S "$ORGANON_TASK_SOCKET" ]] && node -e '
      fetch("http://127.0.0.1:" + process.env.ORGANON_APP_PORT + "/v0.3/version", {
        headers: { Authorization: "Bearer " + process.env.ORGANON_APP_TOKEN },
        signal: AbortSignal.timeout(1000),
      }).then(r => process.exit(r.ok ? 0 : 1)).catch(() => process.exit(1))
    '; then
      return
    fi
    sleep 0.1
  done
  echo "The Application Server did not start." >&2
  return 1
}

start_demo() {
  local base="${XDG_DATA_HOME:-$HOME/.local/share}/organon/dashboard"
  export PATH="$(pg_config --bindir):$PATH"
  mkdir -p -m 700 "$base"
  export PGDATA="$base/data" PGHOST="$base" PGPORT=5432 PGUSER="$(id -un)"
  export DATABASE_URL="postgresql://$PGUSER@localhost/dashboard_v4?host=$PGHOST"

  if [[ ! -f "$PGDATA/PG_VERSION" ]]; then
    initdb --auth-local=peer --auth-host=reject --encoding=UTF8 --no-locale
  fi
  if ! pg_ctl status >/dev/null; then
    pg_ctl -l "$base/postgres.log" -o "-c listen_addresses='' -k '$PGHOST'" -w start
    started_postgres=yes
  fi

  if [[ $(psql -X -d postgres -Atc "SELECT count(*) FROM pg_database WHERE datname='dashboard_v4'") == 0 ]]; then
    createdb dashboard_v4
  fi
  prisma generate --no-hints
  prisma migrate deploy

  # Only import the three example data sections, never the dump's DDL or users.
  if [[ ! -f "$base/seeded" ]]; then
    awk '/^COPY public\."(Customer|Invoice|Revenue)" /,/^\\\.$/' ../prisma/backups/seed_data.sql |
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
}

if [[ $service == workbench ]]; then start_kernel; fi
if [[ $database == yes ]]; then start_demo; fi

if [[ ${mode:-$default_mode} == --dev ]]; then
  next dev --turbopack --hostname 127.0.0.1
else
  next build --turbopack
  next start --hostname 127.0.0.1
fi
