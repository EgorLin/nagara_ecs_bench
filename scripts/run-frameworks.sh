#!/usr/bin/env bash
set -euo pipefail

entities="${1:-100000}"
core="${2:-2}"
csv="${3:-results/frameworks.csv}"
derived="${4:-results/frameworks-derived.csv}"

cargo build --release
bin=./target/release/nagara_ecs_bench

mkdir -p "$(dirname "$csv")" "$(dirname "$derived")"
taskset -c "$core" "$bin" \
  --manifest matrix.toml \
  --entities "$entities" \
  --protocol gate \
  --core "$core" \
  --csv "$csv" \
  --derived "$derived"
