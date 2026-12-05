# Gate 0 harness changes

This log tracks harness changes made for Gate 0. Status values:

- **Owned here** — implemented in this change set (CI, Miri, docs).
- **In flight (other agents)** — harness or adapter code owned by other agents. These
  may land on the same `gate0` branch and are not verified by this document.

## Harness and measurement

| Change | Area | Status |
| --- | --- | --- |
| Type-lane `update` moved after spawn, so plan rebuild is outside the timed pass | iteration / type lanes | In flight (other agents) |
| Seeded TyK values (deterministic type-lane payloads) | type lanes | In flight (other agents) |
| Block loops use `iter().zip()` instead of indexed loops | block-iteration cells | In flight (other agents) |
| Per-arm instability reporting, plus `excluded_config_count` in output | reporting | In flight (other agents) |
| Parallel pinning (`parallel` cells pinned to core sets; unpinned lanes labelled) | parallel cells | In flight (other agents) |
| Payload postconditions and validation gaps: each cell asserts the post-state of its payload, and known validation gaps are listed | all cells | In flight (other agents) |

## New cells

| Cell | Purpose | Status |
| --- | --- | --- |
| docs-pattern | Documentation-style access pattern | In flight (other agents) |
| fold / for_each | Fold and `for_each` iteration over query results | In flight (other agents) |
| blocks | Block-level iteration | In flight (other agents) |
| bulk despawn | Despawn of a large batch in one call | In flight (other agents) |
| sparse Changed | `Changed` filter over sparsely changed components | In flight (other agents) |
| clustered types | Entities whose type clusters are grouped | In flight (other agents) |
| mixed bundles | Spawns with mixed bundle shapes | In flight (other agents) |

## CI and Miri

| Change | File | Status |
| --- | --- | --- |
| Bench CI `bench-smoke` job: builds release and runs two probes (creation `spawn_batch` 1k, iteration `read_components` 10k). Verifies CSVs are non-empty with `test -s`. Does not run the full sweep. | `.github/workflows/ci.yml` (bench) | **Owned here** |
| Library CI `release` job: `cargo test --release --all-targets` | `nagara_ecs/.github/workflows/ci.yml` | **Owned here** |
| Library CI `aarch64-check` job: `cargo check --target aarch64-unknown-linux-gnu --all-targets`. No cross linker is needed for `check`. | `nagara_ecs/.github/workflows/ci.yml` | **Owned here** |
| Library Miri job extended with `storage::page::tests`, `storage::directory::tests`, `regression::{dense_iter,query_mut,query_read,structural_edits,batch}`, `parallel_query`. Retains `public_api`, `structural_traversal`, `wide_despawn`, `filtered_batch_despawn`. | `nagara_ecs/.github/workflows/ci.yml` | **Owned here** |
| Cargo cache added to every library job, keyed per job | `nagara_ecs/.github/workflows/ci.yml` | **Owned here** |
| `SAFETY.md` documents unsafe invariants and Miri commands | `nagara_ecs/SAFETY.md` | **Owned here** |
| Micro binary and bench adapters | bench `src/` | In flight (other agents) |

## Running the Gate 0 baseline

No wrapper script was added. The existing sweep is run once, manually, on a quiet
host from the repo root. The existing `scripts/run_sweep.py` writes CSVs to
`--output-dir`, and `--report` generates the Markdown/CSV summary.

```sh
python3 scripts/run_sweep.py --protocol gate --output-dir results/gate0-baseline --report
```

`PARALLEL_CORES` is not a knob in the current sweep. Parallel cells use the
library's default thread count (`available_parallelism` capped at 8). Do not run
this command as part of CI. It is a long run.

## Miri targets

Run locally with nightly. The CI `miri` job runs the same list:

```sh
cargo +nightly miri setup
cargo +nightly miri test --lib storage::page::tests
cargo +nightly miri test --lib storage::directory::tests
cargo +nightly miri test --lib regression::dense_iter
cargo +nightly miri test --lib regression::query_mut
cargo +nightly miri test --lib regression::query_read
cargo +nightly miri test --lib regression::structural_edits
cargo +nightly miri test --lib regression::batch
cargo +nightly miri test --test parallel_query
```

The `regression::` entries are a representative subset. The full set is not run
under Miri because of runtime.

## Known gaps

- Full sweep results are not yet produced for the Gate 0 branch.
- The smoke probes validate that the harness runs and writes output. They do not
  check performance numbers.
- Tag-presence writes are not covered by the query `check_access` audit. See
  `nagara_ecs/SAFETY.md` section 3.
