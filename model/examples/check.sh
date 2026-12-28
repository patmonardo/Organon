#!/usr/bin/env bash
# Check the TypeScript readers and Studio declarations without generating apps.
set -euo pipefail
cd "$(dirname "$0")"
echo "Checking Type System"
../node_modules/.bin/tsc --noEmit -p type-system
../../node_modules/.bin/tsx --tsconfig tsconfig.json studio.ts check
