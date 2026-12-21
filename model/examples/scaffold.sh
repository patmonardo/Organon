#!/usr/bin/env bash
# Keep each installed app and its Dataset together.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
build_drivers() (
  cd "$root"
  CARGO_PROFILE_DEV_DEBUG=0 cargo build --locked -j 4 -p gds "$@"
)

# The optional example checks compile both drivers once.
if [[ ${1:-} == --build-drivers ]]; then
  build_drivers --example dataset_mvc --example dataset_doctrine
  exit
fi

name=${PWD##*/}
mode=${1:-check}
case "$name" in
  business-forms|business-dashboard) driver=dataset_mvc ;;
  organon-doctrine) driver=dataset_doctrine ;;
  *) echo "Run from a Dashboard example directory." >&2; exit 2 ;;
esac
[[ "$PWD" == "$root/model/examples/$name" ]] || exit 2
case "$mode" in
  check|--regenerate|--preview|--check-build) ;;
  --architecture) [[ $name == business-forms ]] || exit 2 ;;
  *) echo "Unknown scaffold mode $mode" >&2; exit 2 ;;
esac

if [[ ${ORGANON_SCAFFOLD_PREBUILT:-} != 1 ]]; then
  build_drivers --example "$driver"
fi
target=${CARGO_TARGET_DIR:-target}
[[ $target == /* ]] || target="$root/$target"
kernel="$target/debug/examples/$driver"

# A sibling directory keeps the same SDK imports and relative Kernel paths.
# Only the package inputs and dependencies are shared with the running demo.
if [[ $mode == --check-build ]]; then
  build_dir=$(mktemp -d "$root/model/examples/.check-$name-XXXXXXXX")
  trap 'rm -rf -- "$build_dir"' EXIT
  cp package.json *.gdsl *.test.ts tsconfig.json *.config.* "$build_dir/"
  if [[ $driver == dataset_doctrine ]]; then
    cp -R components "$build_dir/"
  else
    mkdir "$build_dir/prisma"
  fi
  ln -s "$PWD/node_modules" "$build_dir/node_modules"
  export PATH="$PWD/node_modules/.bin:$PATH"
  export XDG_STATE_HOME="$build_dir/.state"
  unset MVC_TEST_DATABASE DATABASE_URL
  cd "$build_dir"
fi

contact=../business-forms/contact.gdsl
if [[ $mode == --architecture ]]; then
  if [[ -d .mvc-language ]]; then exec "$kernel" --inspect .mvc-language; fi
  scratch=$(mktemp -d /tmp/organon-language-XXXXXXXX)
  trap 'rm -rf -- "$scratch"' EXIT
  "$kernel" --init "$scratch/language"
  exit
fi

# A new design may differ from the installation. Check edits against the
# installed records first, before generating or moving any application files.
if [[ $mode == --regenerate && -e .frame ]]; then
  case "$name" in
    business-forms) "$kernel" --verify-standalone . ;;
    business-dashboard) "$kernel" --verify-installed . ;;
    organon-doctrine) "$kernel" --verify-installed ;;
  esac
fi

if [[ $mode != check || ! -e .frame ]]; then
  paths=(app .frame)
  if [[ $driver == dataset_mvc ]]; then paths+=(prisma/schema.prisma .mvc-language); fi
  if [[ $mode != --preview && ! -e .frame ]]; then
    for path in "${paths[@]}"; do
      if [[ -e $path || -L $path ]]; then
        echo "Unrecorded $path. Keeping it intact. Run pnpm preview to compare." >&2
        exit 1
      fi
    done
  fi
  if [[ $mode == --preview ]]; then
    scratch=$(mktemp -d "/tmp/organon-$name-XXXXXXXX")
  else
    state="${XDG_STATE_HOME:-$HOME/.local/state}/organon/scaffolds/$name"
    mkdir -p -m 700 "$state"
    scratch=$(mktemp -d "$state/run-XXXXXXXX")
  fi
  candidate="$scratch/candidate"
  if [[ $driver == dataset_mvc ]]; then "$kernel" --init "$scratch/language"; fi
  case "$name" in
    business-forms) "$kernel" --generate "$scratch/language" "$contact" "$candidate" ;;
    business-dashboard) "$kernel" --dashboard "$scratch/language" "$contact" dashboard.gdsl "$candidate" ;;
    organon-doctrine) "$kernel" --generate "$candidate" ;;
  esac
  if [[ $driver == dataset_mvc ]]; then mv "$scratch/language" "$candidate/.mvc-language"; fi
  if [[ $mode == --preview ]]; then echo "Review $candidate"; exit; fi

  if [[ -e .frame ]]; then
    for path in "${paths[@]}"; do
      if [[ ! -e $path || -L $path ]]; then
        echo "Missing or linked $path. Keeping the installation intact." >&2
        exit 1
      fi
    done
    if [[ $driver == dataset_mvc ]]; then
      diff -u prisma/schema.prisma "$candidate/prisma/schema.prisma" || {
        echo "Storage changed. Review the migration in $candidate before installing." >&2
        exit 1
      }
      mkdir "$scratch/prisma"
    fi
    echo "Previous generation saved in $scratch"
    for path in "${paths[@]}"; do mv -T "$path" "$scratch/$path"; done
  fi
  for path in "${paths[@]}"; do mv -T "$candidate/$path" "$path"; done
  if [[ $driver == dataset_mvc ]]; then rmdir "$candidate/prisma"; fi
  rmdir "$candidate"
  if [[ ! -e "$scratch/.frame" ]]; then rmdir "$scratch"; fi
fi

case "$name" in
  business-forms) "$kernel" --inspect . "$contact" ;;
  business-dashboard)
    mkdir -p public/customers public/icons
    cp -n ../../workbench/public/customers/*.png public/customers/
    cp -n ../../workbench/public/icons/favicon.ico public/icons/
    "$kernel" --check-dashboard . "$contact" dashboard.gdsl ;;
  organon-doctrine) "$kernel" --check ;;
esac

if [[ $mode == --check-build ]]; then
  if [[ $driver == dataset_mvc ]]; then prisma generate --no-hints; fi
  vitest run
  # The Dashboard already builds Contact. Keep its standalone contract tests.
  if [[ $name == business-forms ]]; then
    next typegen
    tsc --noEmit
  else
    next build --webpack
  fi
fi
