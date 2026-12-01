#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/../.."
for f in gds/examples/proc_*.rs; do
  name=${f##*/}
  name=${name%.rs}
  echo "$name:"
  cargo run -p gds --example "$name"
done | tee > "gds/examples/proc.txt" 2>&1
