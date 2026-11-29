#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/../.."
for f in gds/examples/dataset_bf_*.rs; do
  name=${f##*/}
  name=${name%.rs}
  echo "$name:"
  cargo run -p gds --example "$name"
done | tee > gds/examples/dataset_bf.txt 2>&1
