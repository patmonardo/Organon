#!/usr/bin/env bash
set -euo pipefail

group=${1:-mf}
if (( $# > 1 )); then
  echo "Usage: $0 [mf|lf|bf|dsl]" >&2
  exit 2
fi
case "$group" in
  mf|lf|bf|dsl) ;;
  *)
    echo "Usage: $0 [mf|lf|bf|dsl]" >&2
    exit 2
    ;;
esac

cd "$(dirname "$0")/../.."
if [[ "$group" != bf ]]; then
  exec > "gds/examples/dataset_${group}.txt"
fi
for f in gds/examples/dataset_${group}_*.rs; do
  name=${f##*/}
  name=${name%.rs}
  echo "$name:"
  cargo run -p gds --example "$name"
done
