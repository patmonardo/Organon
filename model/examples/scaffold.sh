#!/usr/bin/env bash
# Keep each installed app and its Dataset together.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
build_drivers() (
  cd "$root"
  CARGO_PROFILE_DEV_DEBUG=0 cargo build --locked -j 4 -p gds "$@"
)

name=business-dashboard
driver=dataset_mvc
mode=${1:-check}
[[ "$PWD" == "$root/model/examples/$name" ]] || exit 2
case "$mode" in
  check|--regenerate|--preview|--check-build) ;;
  *) echo "Unknown scaffold mode $mode" >&2; exit 2 ;;
esac

contact=../business-forms/contact.gdsl
if [[ ! -f "$root/gds/examples/$driver/main.rs" || ! -f "$contact" ]]; then
  echo "Business Dashboard needs the MVC generator and Contact design. The existing installation was left unchanged." >&2
  exit 1
fi
build_drivers --example "$driver"
target=${CARGO_TARGET_DIR:-target}
[[ $target == /* ]] || target="$root/$target"
kernel="$target/debug/examples/$driver"

# A sibling directory keeps the same SDK imports and relative Kernel paths.
# Only the package inputs and dependencies are shared with the running demo.
if [[ $mode == --check-build ]]; then
  build_dir=$(mktemp -d "$root/model/examples/.check-$name-XXXXXXXX")
  trap 'rm -rf -- "$build_dir"' EXIT
  cp package.json *.gdsl *.test.ts tsconfig.json *.config.* "$build_dir/"
  mkdir "$build_dir/prisma"
  ln -s "$PWD/node_modules" "$build_dir/node_modules"
  export PATH="$PWD/node_modules/.bin:$PATH"
  export XDG_STATE_HOME="$build_dir/.state"
  unset MVC_TEST_DATABASE DATABASE_URL
  cd "$build_dir"
fi

# A new design may differ from the installation. Check edits against the
# installed records first, before generating or moving any application files.
if [[ $mode == --regenerate && -e .frame ]]; then
  "$kernel" --verify-installed .
fi

if [[ $mode != check || ! -e .frame ]]; then
  paths=(app .frame prisma/schema.prisma .mvc-language)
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
  "$kernel" --init "$scratch/language"
  "$kernel" --dashboard "$scratch/language" "$contact" dashboard.gdsl "$candidate"
  mv "$scratch/language" "$candidate/.mvc-language"
  if [[ $mode == --preview ]]; then echo "Review $candidate"; exit; fi

  if [[ -e .frame ]]; then
    for path in "${paths[@]}"; do
      if [[ ! -e $path || -L $path ]]; then
        echo "Missing or linked $path. Keeping the installation intact." >&2
        exit 1
      fi
    done
    diff -u prisma/schema.prisma "$candidate/prisma/schema.prisma" || {
      echo "Storage changed. Review the migration in $candidate before installing." >&2
      exit 1
    }
    mkdir "$scratch/prisma"
    echo "Previous generation saved in $scratch"
    for path in "${paths[@]}"; do mv -T "$path" "$scratch/$path"; done
  fi
  for path in "${paths[@]}"; do mv -T "$candidate/$path" "$path"; done
  rmdir "$candidate/prisma"
  rmdir "$candidate"
  if [[ ! -e "$scratch/.frame" ]]; then rmdir "$scratch"; fi
fi

mkdir -p public/customers public/icons
cp -n ../../workbench/public/customers/*.png public/customers/
cp -n ../../workbench/public/icons/favicon.ico public/icons/
"$kernel" --check-dashboard . "$contact" dashboard.gdsl

if [[ $mode == --check-build ]]; then
  prisma generate --no-hints
  vitest run
  next build --webpack
fi
