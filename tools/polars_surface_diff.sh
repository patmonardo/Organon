#!/usr/bin/env bash
# Compare explicit Rust client methods. Run from any directory.
set -euo pipefail
export LC_ALL=C
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
reference="${1:-${POLARS_REPO:-$HOME/GitHub/polars}}"
if [[ -d "$reference/crates/polars-python" ]]; then
  reference="$reference/crates/polars-python"
fi
client="$reference/src"
target="$root/gds/src/collections/dataframe"
if [[ ! -f "$client/expr/selector.rs" || ! -f "$client/lazyframe/general.rs" ]]; then
  echo "Expected the Polars checkout or its crates/polars-python directory. Pass a path or set POLARS_REPO." >&2
  exit 1
fi

# PyO3 exposes private Rust methods. On our side count only public methods.
# No Python sources, extension module or Python interpreter are needed.
methods() {
  local path=$1 owner=$2 prefix=$3
  local files=("$path")
  if [[ $owner == GDSDataFrame ]]; then
    files+=("$target/arithmetic.rs" "$target/reductions.rs")
  elif [[ $owner == GDSSeries && $path == "$target/series.rs" ]]; then
    files+=("$target/comparison.rs" "$target/reductions.rs" "$target/series/manipulation.rs")
  elif [[ $owner == GDSSeries && $path == "$target/reductions.rs" ]]; then
    files+=("$target/series.rs")
  fi
  awk -v owner="$owner" -v prefix="$prefix" '
    /^arithmetic!\(/ && (owner == "GDSDataFrame" || owner == "GDSSeries") {
      split($0, args, /[(, ]+/)
      print args[2]
      if (owner == "GDSDataFrame") print args[3]
    }
    /^impl / { active = ($2 == owner && $3 == "{") }
    /^}/ { active = 0 }
    active && /^    (pub )?fn [a-zA-Z_]/ {
      if (owner !~ /^Py/ && $1 != "pub") next
      name = ($1 == "pub" ? $3 : $2)
      sub(/[^a-zA-Z0-9_].*/, "", name)
      if (name ~ /^__/) next
      sub("^" prefix, "", name)
      print name
    }
    owner == "Selector" && /^pub fn [a-zA-Z_]/ {
      name = $3
      sub(/[^a-zA-Z0-9_].*/, "", name)
      print name
    }
  ' "${files[@]}" | sort -u
}
declare -A compared_expr
compare() {
  local source=$1 py_type=$2 dest=$3 rust_type=$4 prefix=${5:-}
  if [[ $source == expr/* ]]; then
    compared_expr["$source.rs"]=1
  fi
  local upstream local_names
  upstream="$(methods "$client/$source.rs" "$py_type" "$prefix")"
  local_names="$(methods "$target/$dest.rs" "$rust_type" '')"
  if [[ -z "$upstream" || -z "$local_names" ]]; then
    echo "No explicit methods found for $source or $dest. Review source layout." >&2
    exit 1
  fi
  printf '\n## %s.rs → %s.rs\n\n' "$source" "$dest"
  local matched total
  matched="$(comm -12 <(printf '%s\n' "$upstream") <(printf '%s\n' "$local_names") | wc -l)"
  total="$(printf '%s\n' "$upstream" | wc -l)"
  printf 'Matching explicit names for %s: %s of %s.\n\n' "$rust_type" "$matched" "$total"
  printf 'Upstream names without a local spelling\n\n'
  comm -23 <(printf '%s\n' "$upstream") <(printf '%s\n' "$local_names") | sed 's/^/- /'
  printf '\nLocal names without an upstream spelling\n\n'
  comm -13 <(printf '%s\n' "$upstream") <(printf '%s\n' "$local_names") | sed 's/^/- /'
}

echo '# Polars Rust client inventory'
echo
printf 'Reference `%s` at `%s`\n' "$reference" "$(git -C "$reference" rev-parse --short HEAD 2>/dev/null || echo unversioned)"
echo 'Explicit functions and GDS arithmetic! declarations. Names can hide stubs, feature gates or signature differences.'
echo 'Typed scalar operators, other macros and inherited engine methods require manual review.'
compare dataframe/general PyDataFrame frame GDSDataFrame
compare lazyframe/general PyLazyFrame lazy GDSLazyFrame
compare expr/selector PySelector selectors Selector
compare series/general PySeries series GDSSeries
compare series/arithmetic PySeries arithmetic GDSSeries
compare series/comparison PySeries comparison GDSSeries
compare series/aggregation PySeries reductions GDSSeries
compare expr/array PyExpr expressions/array ExprArray arr_
compare expr/array PyExpr namespaces/array ArrayNameSpace arr_
compare expr/binary PyExpr expressions/binary ExprBinary bin_
compare expr/binary PyExpr namespaces/binary BinaryNameSpace bin_
compare expr/categorical PyExpr expressions/categorical ExprCategorical cat_
compare expr/categorical PyExpr namespaces/categorical CategoricalNameSpace cat_
compare expr/datetime PyExpr expressions/datetime ExprDateTime dt_
compare expr/datetime PyExpr namespaces/datetime DateTimeNameSpace dt_
compare expr/extension PyExpr expressions/ext ExprExt ext_
compare expr/extension PyExpr namespaces/ext ExtNameSpace ext_
compare expr/list PyExpr expressions/list ExprList list_
compare expr/list PyExpr namespaces/list ListNameSpace list_
compare expr/map PyExpr expressions/map ExprMap map_
compare expr/map PyExpr namespaces/map MapNameSpace map_
compare expr/meta PyExpr expressions/meta ExprMeta meta_
compare expr/name PyExpr expressions/name ExprName name_
compare expr/string PyExpr expressions/string ExprString str_
compare expr/string PyExpr namespaces/string StringNameSpace str_
compare expr/struct PyExpr expressions/structure ExprStruct struct_
compare expr/struct PyExpr namespaces/structure StructNameSpace struct_

# The engine implements GDSExpr. Count the binding entry points separately
# from the local namespace adapters, since missing wrappers are expected.
printf '\n## Expr and functions\n\n'
printf 'Expression files without a direct adapter comparison. Check engine methods and options separately.\n'
for file in "$client"/expr/*.rs; do
  source=${file#"$client/"}
  [[ -n ${compared_expr[$source]:-} || $source == expr/mod.rs ]] && continue
  owner=PyExpr
  if [[ $source == expr/datatype.rs ]]; then owner=PyDataTypeExpr; fi
  names="$(methods "$file" "$owner" '')"
  if [[ -z $names ]]; then
    printf '\n- %s — check source layout (no explicit %s methods found)\n' "$source" "$owner"
  else
    printf '\n- %s — %s explicit %s methods: %s\n' "$source" \
      "$(wc -l <<< "$names")" "$owner" "$(paste -sd ' ' <<< "$names")"
  fi
done
printf '\n'
printf 'Explicit function names without a local helper, grouped by upstream file.\n'
explicit_function_names() {
  awk '
    /^pub fn / {
      name = $3
      sub(/[^a-zA-Z0-9_].*/, "", name)
      print name
    }
    /^pub use polars::lazy::dsl::\{/ { reexport = 1; next }
    /^};/ { reexport = 0 }
    reexport {
      for (i = 1; i <= NF; i++) {
        sub(/,$/, "", $i)
        if ($i ~ /_horizontal$/) print $i
      }
    }
  ' "$@" | sort -u
}
local_functions="$(explicit_function_names "$target"/functions/*.rs "$target"/functions/*/*.rs)"
for file in "$client"/functions/*.rs; do
  missing="$(comm -23 <(explicit_function_names "$file") <(printf '%s\n' "$local_functions"))"
  if [[ -n $missing ]]; then
    printf '\n- %s — %s\n' "$(basename "$file")" "$(echo "$missing" | paste -sd ' ' -)"
  fi
done
