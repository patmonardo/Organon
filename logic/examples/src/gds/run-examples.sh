#!/usr/bin/env bash
# Run every GDS example and keep the transcript beside them in examples.txt.
#   bash logic/examples/src/gds/run-examples.sh
set -euo pipefail
cd "$(dirname "$0")"
tsx=../../node_modules/.bin/tsx
for f in gds-*.ts; do
  echo "== $f"
  "$tsx" "$f"
done 2>&1 | tee examples.txt
