#!/usr/bin/env bash
# Check Studio declarations without generating apps.
set -euo pipefail
cd "$(dirname "$0")"
../../node_modules/.bin/tsx --tsconfig tsconfig.json studio.ts check
