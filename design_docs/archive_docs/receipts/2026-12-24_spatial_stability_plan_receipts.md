# Spatial stability and reversible focus receipts

Evidence for the [spatial stability plan](../../scenograph_docs/implementation_strategy/2026-12-24_spatial_stability_plan.md).
Run on O-PC (Windows x86-64, Cargo 1.100.0, stable) over base commit `cfdb0aa`
with `CARGO_TARGET_DIR=C:\t\cargo-targets\scenograph`.

## 2026-12-24: incremental neighbor placement and corridor unfold benchmarks

Deterministic `Spiral` (`spacing: 62.0`) plus bounded-degree trail-and-chord
graph fixtures settled to `0` initial non-linked footprint overlaps
(`crates/scenomise/src/incremental/tests.rs`,
`benchmark_100_and_1000_item_neighbor_insertion_and_fold_expansion`), using
`32.0 x 20.0` `Representation::Card` items, `IncrementalPlacementSettings::default()`
(`candidate_sectors: 16`, `corridor_axes: Octant8`, `crossing_weight: 24.0`,
`item_gap: 12.0`, `prior_tether: 2.4`, `static_deadzone: 4.0`,
`active_horizon: 2.5`), and `Relaxation { steps: 45, ..Relaxation::default() }`.

| Fixture | Operation | Baseline displaced (`> 1.0 px`) | Incremental displaced (`> 1.0 px`) | Max shift | Mean shift | Non-linked overlaps | Crossings vs fresh global (`inc / fresh`) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 100 items | `place_neighbors` (`k = 1`, `anchor = 33`) | 100.0% (`(+12, +12)` + global `relax`) | 2.0% (`2 / 100`) | 1.69 px | 0.05 px | 0 | n/a |
| 100 items | `place_neighbors` (`k = 4`, `anchor = 33`) | 100.0% | 3.0% (`3 / 100`) | 10.57 px | 0.23 px | 0 | n/a |
| 100 items | `place_neighbors` (`k = 8`, `anchor = 33`) | 100.0% | 3.0% (`3 / 100`) | 12.82 px | 0.22 px | 0 | `1126 / 1178` (`0.96x`) |
| 100 items | `unfold_corridor` (8-member fold at `25`) | 100.0% (bare fold clear + global `relax`) | 4.3% (`4 / 93`) | 91.03 px | 1.36 px | 0 | `1108 / 935` (`1.19x`) |
| 1,000 items | `place_neighbors` (`k = 1`, `anchor = 333`) | 100.0% (`(+12, +12)` + global `relax`) | 0.0% (`0 / 1000`) | 0.08 px | 0.00 px | 0 | n/a |
| 1,000 items | `place_neighbors` (`k = 4`, `anchor = 333`) | 100.0% | 0.5% (`5 / 1000`) | 3.75 px | 0.01 px | 0 | n/a |
| 1,000 items | `place_neighbors` (`k = 8`, `anchor = 333`) | 100.0% | 0.4% (`4 / 1000`) | 10.98 px | 0.02 px | 0 | `121694 / 120699` (`1.01x`) |
| 1,000 items | `unfold_corridor` (8-member fold at `250`) | 100.0% (bare fold clear + global `relax`) | 0.7% (`7 / 993`) | 88.58 px | 0.23 px | 0 | `120432 / 113698` (`1.06x`) |

Repeated execution of `place_neighbors` (`size = 100`, `k = 4`) produced
bit-identical `IncrementalReport` values and `Scene::items` transforms.

## 2026-12-24: workspace verification gates

- `cargo test --workspace --all-features`: 538 passed, 0 failed across 23 test
  suites (`mere-curation` 9, `scenery` 5, `sceneshifter` 0, `sceno` 45,
  `sceno-backdrops` 12, `scenograph` 124 unit + 1 doctest, `scenomise` 273 unit
  + 7 integration, `scenotime` 51 unit + 11 integration).
- All 3 existing F45 `Hold::Anchored` tests in `crates/scenomise/src/relax/tests.rs`
  (`seeded_items_relax_and_anchored_items_end_home`,
  `per_item_roles_override_the_recipe_role`, and
  `an_anchored_arrangement_holds_its_shape`) passed unchanged alongside the 2
  new `relax_incremental` tests.
- All 5 `FocusSession` tests in `crates/scenery/src/focus/tests.rs` passed:
  untouched enter/pan/exit bit-identity (`0.0` residual drift across `Score`,
  `SeedBook`, `Fold` state, and `Scene`), drag onto vacated `pre_focus_home`
  with local `relax_incremental` nudge and `0.0` distant drift, encoded-axis
  projection lock, folded-neighbor stand-in deduplication with in-focus
  `unfold_corridor` and `undo_fold`, and two-occurrence `SourceRef` drag
  isolation with `PinScope::Occurrence` vs `PinScope::Source` precedence.
- `cargo clippy --all-targets`: exited 0 (zero warnings in all new and modified
  files).
- `cargo check --workspace --target wasm32-unknown-unknown --all-features`:
  exited 0.
- `cargo check --workspace --target wasm32-wasip2`: exited 0.
- `house line-ceiling`, `house decisions check`, and `house convergence`:
  exited 0.
- Not run: consumer caller wiring in `graphshell` (`cartography` neighbor mint
  and fold expand hooks) and headed visual checks in Turnstone or Cambium.
