#!/usr/bin/env bash
# Check fresh generated sources independently of any installed demos.
set -euo pipefail
cd "$(dirname "$0")"
bash scaffold.sh --build-drivers
export ORGANON_SCAFFOLD_PREBUILT=1
for example in business-forms business-dashboard organon-doctrine; do
  echo "Checking $example"
  (cd "$example" && bash ../scaffold.sh --check-build)
done
