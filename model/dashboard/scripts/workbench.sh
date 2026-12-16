#!/usr/bin/env bash
# Start one local Application Server and connect both Algorithms and Jobs to it.
set -euo pipefail
cd "$(dirname "$0")/.."
case "$*" in
  ""|--demo|"--demo --production") ;;
  *) echo "Usage: pnpm workbench [--demo [--production]]" >&2; exit 2 ;;
esac
root="$(cd ../.. && pwd)"
export ORGANON_APP_PORT="${ORGANON_APP_PORT:-8080}"
export ORGANON_APP_TOKEN="${ORGANON_APP_TOKEN:-$(node -p 'crypto.randomUUID()')}"
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
(
  cd "$root"
  cargo build --locked -j 3 -p gds --features rest --bin applications_http
)
runtime="$(mktemp -d)"
export ORGANON_TASK_SOCKET="$runtime/tasks.sock"
cleanup() {
  if [[ -n "${server:-}" ]]; then
    kill "$server" 2>/dev/null || true
    wait "$server" 2>/dev/null || true
  fi
  rm -f "$ORGANON_TASK_SOCKET"
  rmdir "$runtime"
}
trap cleanup EXIT
"${CARGO_TARGET_DIR:-$root/target}/debug/applications_http" "$ORGANON_APP_PORT" &
server=$!
# Wait for this child to open its own monitor before starting the Dashboard.
for _ in {1..100}; do
  kill -0 "$server" 2>/dev/null || { wait "$server"; exit 1; }
  if [[ -S "$ORGANON_TASK_SOCKET" ]] && node -e '
    fetch("http://127.0.0.1:" + process.env.ORGANON_APP_PORT + "/v0.3/version", {
      headers: { Authorization: "Bearer " + process.env.ORGANON_APP_TOKEN },
      signal: AbortSignal.timeout(1000),
    }).then(r => process.exit(r.ok ? 0 : 1)).catch(() => process.exit(1))
  '; then
    if [[ ${1:-} == --demo ]]; then
      if [[ ${2:-} == --production ]]; then
        bash scripts/demo.sh
      else
        bash scripts/demo.sh --dev
      fi
    else
      node_modules/.bin/next dev --webpack --hostname 127.0.0.1
    fi
    exit
  fi
  sleep 0.1
done
echo "The Application Server did not start." >&2
exit 1
