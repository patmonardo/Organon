#!/usr/bin/env bash
set -euo pipefail

# Use the running demo's private cluster and a fresh database for every run.
export PGHOST="${XDG_DATA_HOME:-$HOME/.local/share}/organon/dashboard"
export PGPORT=5432 PGUSER="$(id -un)"
if ! pg_isready -q -d postgres; then
  echo 'Start the local dashboard demo before running test:db.' >&2
  exit 1
fi
database="dashboard_test_$$"
createdb "$database"
trap 'dropdb "$database"' EXIT
export DATABASE_URL="postgresql://$PGUSER@localhost/$database?host=$PGHOST"
prisma migrate deploy
vitest run --no-file-parallelism app/model
