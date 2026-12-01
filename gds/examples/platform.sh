#!/usr/bin/env bash
# Run one Platform example group and keep its transcript beside the examples.
#
#   bash gds/examples/platform.sh form        # form_*.rs       -> form.txt
#   bash gds/examples/platform.sh graphframe  # graphframe_*.rs -> graphframe.txt
#   bash gds/examples/platform.sh taskframe   # taskframe_*.rs  -> taskframe.txt
#   bash gds/examples/platform.sh shell       # shell_*.rs      -> shell.txt
#   bash gds/examples/platform.sh eval        # eval_*.rs       -> eval.txt
set -euo pipefail

group=${1:-form}
if (( $# > 1 )); then
  echo "Usage: $0 [form|graphframe|taskframe|shell|eval]" >&2
  exit 2
fi
case "$group" in
  form|graphframe|taskframe|shell|eval) ;;
  *)
    echo "Usage: $0 [form|graphframe|taskframe|shell|eval]" >&2
    exit 2
    ;;
esac

cd "$(dirname "$0")/../.."
for f in gds/examples/${group}_*.rs; do
  name=${f##*/}
  name=${name%.rs}
  echo "$name:"
  cargo run -p gds --example "$name"
done | tee > "gds/examples/${group}.txt" 2>&1
