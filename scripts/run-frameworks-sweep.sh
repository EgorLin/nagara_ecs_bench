#!/usr/bin/env bash
# Full cross-framework gate sweep. Run on a quiet host from the repo root:
#   ./scripts/run-frameworks-sweep.sh
set -euo pipefail

bin=./target/release/nagara_ecs_bench
manifest="${MANIFEST:-matrix.toml}"
entities=(1000 10000 100000)
families=(creation mutation despawn read write query tracking structural_iter lookup)
types=64,256,512,1024

if [[ -z "${PARALLEL_CORES:-}" ]]; then
  if command -v nproc >/dev/null 2>&1; then
    ncpu=$(nproc)
  else
    ncpu=$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 1)
  fi
  # Parallel cells use the library's full thread count. Pin them to all
  # logical CPUs; restricting to physical cores starves 8 workers.
  if (( ncpu > 1 )); then
    PARALLEL_CORES="0-$((ncpu - 1))"
  else
    PARALLEL_CORES="0"
  fi
fi
single_core_type_lanes=(
  creation/spawn_bundle
  despawn/despawn_all_entities
  read/read_components
  read/read_components_block
  write/write_components
  write/write_components_block
)
parallel_type_lanes=(par_write_heavy par_read_heavy)

jobs=()
for n in "${entities[@]}"; do
  for family in "${families[@]}"; do
    jobs+=("$n/$family")
  done
done
for n in "${entities[@]}"; do
  for lane in "${single_core_type_lanes[@]}"; do
    jobs+=("$n/$lane")
  done
done
for n in "${entities[@]}"; do
  jobs+=("$n/parallel")
  for workload in "${parallel_type_lanes[@]}"; do
    jobs+=("$n/parallel/$workload")
  done
done
total=${#jobs[@]}

cargo build --release --bin nagara_ecs_bench
core=$("$bin" --manifest "$manifest" --print-pinned-core)
mkdir -p results

for i in "${!jobs[@]}"; do
  IFS=/ read -r n family workload <<< "${jobs[i]}"
  step=$((i + 1))
  label="N=$n $family"
  out="results/sweep-$n-$family"
  cmd=("$bin" --manifest "$manifest" --family "$family" --entities "$n" --protocol gate)

  if [[ -n "$workload" ]]; then
    label+="/$workload types=$types"
    out="results/sweep-$n-t-$workload"
    cmd+=(--workload "$workload" --components 2 --types "$types")
  fi

  if [[ "$family" == parallel ]]; then
    if command -v taskset >/dev/null 2>&1; then
      label+=" cores=$PARALLEL_CORES"
      cmd=(taskset -c "$PARALLEL_CORES" "${cmd[@]}")
    else
      label+=" unpinned (taskset unavailable, wanted cores=$PARALLEL_CORES)"
    fi
  elif command -v taskset >/dev/null 2>&1; then
    label+=" core=$core"
    cmd=(taskset -c "$core" "${cmd[@]}" --core "$core")
  else
    label+=" unpinned (taskset unavailable)"
  fi
  cmd+=(--csv "$out.csv" --derived "$out-derived.csv")

  printf '[%d/%d] %s\n' "$step" "$total" "$label" >&2
  "${cmd[@]}" || {
    status=$?
    printf '[%d/%d] FAILED (exit %d): %s\n' "$step" "$total" "$status" "$label" >&2
    exit "$status"
  }
done

printf 'Completed %d runs. CSVs: results/sweep-*.csv\n' "$total" >&2
