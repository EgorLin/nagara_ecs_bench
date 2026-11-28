#!/usr/bin/env bash
set -euo pipefail

entities="${1:-100000}"
core="${2:-2}"
csv="${3:-results/frameworks.csv}"
derived="${4:-results/frameworks-derived.csv}"

cargo build --release
bin=./target/release/nagara_ecs_bench

mkdir -p "$(dirname "$csv")" "$(dirname "$derived")"
cmd=(
  "$bin"
  --manifest matrix.toml
  --entities "$entities"
  --protocol gate
  --csv "$csv"
  --derived "$derived"
)
if command -v taskset >/dev/null 2>&1; then
  taskset -c "$core" "${cmd[@]}" --core "$core"
else
  printf 'note: taskset unavailable, running unpinned\n' >&2
  "${cmd[@]}"
fi
