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

## 2026-12-25 Placement and Focus probes

Windows x86-64, Scenograph `219d79eb9a50df50faa9fa50bf1ef42a3463427c`.
`cargo test --target-dir C:\t\cargo-targets\scenograph -p scenery -p scenomise --lib --offline`
passed 5 scenery and 273 scenomise tests, including the existing displacement
fixture. The build warned about unused `time_range` in
`crates/scenomise/src/opened_link/timeline.rs`. This was a native library run.

Separate public API calls used a temporary Rust driver linked to the same
debug libraries. Coordinates below are local scene units. Use
[the Focus card helper](../../../crates/scenery/src/focus/tests.rs) for 36 × 22
visible cards with identity scale and rotation. Use default settings unless
specified. These are observations on this revision, before any fixes.

| Operation and inputs | Observed result |
| --- | --- |
| Root (0, 0), sole direct neighbour (−180, 40), Focus slot (54, 0). Drag to (999, 88) with x encoded, then exit | (54, 88). Expected (−180, 88) |
| Same setup, only `mark_linked`, then exit | (54, 0). This is current link semantics |
| Same setup, external base move to (333, 333) during Focus, no touches, then exit | Reverted to (−180, 40). This simulates another writer through the public API |
| `place_neighbors` with parent (0, 0) and sole new child (600, 0) supplied as `Hold::Pinned` | Child moved to (48, 0) |
| Two unlinked cards at local (0, 0), second fresh in a child space translated by (1000, 0). Run `relax_incremental` | Local y values changed to −0.19932 and 49.83512 |
| Unlinked row at x = 0, 34, 72, 110 and y = 0. First item fresh and pinned. Reach is 18 × (1 + 3.5) + 18 = 99. Run `relax_incremental` | Exterior x moved from 110 to 113.999985. Repeated with one step and zero repulsion to isolate cleanup, same result |
| Focus a fold with stand-in and two hidden members at (200, 0), root (0, 0), blocker (250, 0). Pull one hidden member, expand, exit, undo | Fold list equal, items unequal. First hidden member ended at (174.40105, 47) |
| Parent and new child start at (0, 0), joined by a unit-weight stroke. Run `place_neighbors` with no pins. Check centre deltas against actual extents | 32 × 20 pair separated horizontally by 42.459106. 220 × 140 pair separated by 200.49136, overlapping by 19.50864. Both give zero non-linked overlaps |
| Adapt [the notes fixture](../../../crates/scenomise/src/incremental/projection_tests.rs) to `geographic`, both axes reading field `y`, spacing 56. Change `n-01` from 1 to 17.5, advance data and provenance to r2 with no additions or relations | Both scores say (17.5, 17.5). Fresh compile gives (980, 980), incremental refresh keeps (56, 56) |

The driver printed `prior_tether = 3.5`, `static_deadzone = 1.2` and
`active_horizon = 3.5`. The December 24 table lists 2.4, 4.0 and 2.5.
The passing fixture asserts limits. It does not reconstruct the earlier
measurements or establish which settings produced that table. No Map
latency, user study, visual comparison or Wasm run was performed here.

## 2026-12-25 Fixed placement experiment

Scenograph `219d79e`, native debug libraries, temporary Rust driver. Reused
the [deterministic graph fixture](../../../crates/scenomise/src/incremental/tests.rs)
including its starting relaxation and separation. Held every existing
32 × 20 card fixed during insertion. Tried every parent independently.

The driver visited offsets on a four-unit lattice in order of increasing
squared distance, then x and y. It greedily reserved up to eight slots.
Each pair involving a newcomer had to differ by at least 44 units in x or
32 in y, including against its parent. The second pass also rejected a
straight segment from the parent crossing or touching another card, and a
new card blocking an earlier segment. The table counts parents where all
requested additions fit. Radii are in scene units.

| Existing | Added | Bounds only, radius 88 | Clear segments, radius 44 | Clear segments, radius 88 | Clear segments, radius 132 |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 100 | 1 | 100 | 100 | 100 | 100 |
| 100 | 4 | 100 | 33 | 100 | 100 |
| 100 | 8 | 98 | 0 | 47 | 98 |
| 1,000 | 1 | 1,000 | 953 | 1,000 | 1,000 |
| 1,000 | 4 | 1,000 | 158 | 991 | 1,000 |
| 1,000 | 8 | 895 | 0 | 237 | 902 |

The driver rechecked accepted positions against the full fixture. No
existing card moved and no relaxation ran during the search. This tests
feasibility only. It does not measure frame latency or optimize link
crossings. It omits heterogeneous sizes, existing routes obstructed by new
cards, rotated shapes, pins and actual host input. A failed greedy search
does not prove that no packing exists.
