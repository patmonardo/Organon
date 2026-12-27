#!/usr/bin/env bash
# Run one local Kernel per Studio session. Standard "dev" still accepts an external server.
set -euo pipefail
cd "$(dirname "$0")/.."
root="$(cd ../../.. && pwd)"
target=${CARGO_TARGET_DIR:-target}
[[ $target == /* ]] || target="$root/$target"
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
(cd "$root" && cargo build --locked -j 2 -p gds --features rest --bin applications_http)

export ORGANON_APP_PORT="${ORGANON_APP_PORT:-8080}"
export ORGANON_APP_TOKEN="$(node -p 'crypto.randomUUID()')"
studio=
cleanup() {
  if [[ -n $studio ]]; then kill "$studio" 2>/dev/null || true; fi
  kill "$kernel" 2>/dev/null || true
  wait || true
}
"$target/debug/applications_http" "$ORGANON_APP_PORT" &
kernel=$!
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Check the authenticated API before starting Next. Never log or persist the token.
for _ in {1..30}; do
  kill -0 "$kernel" 2>/dev/null || { wait "$kernel"; exit 1; }
  if node -e '
    fetch("http://127.0.0.1:" + Number(process.env.ORGANON_APP_PORT) + "/v0.3/version", {
      headers: { Authorization: "Bearer " + process.env.ORGANON_APP_TOKEN },
      redirect: "error", signal: AbortSignal.timeout(1000),
    }).then(r => process.exit(r.ok ? 0 : 1)).catch(() => process.exit(1))
  '; then
    next dev --hostname 127.0.0.1 "$@" &
    studio=$!
    wait -n "$kernel" "$studio"
    exit
  fi
  sleep 0.1
done
echo "The local Kernel Application Server did not become ready." >&2
exit 1
