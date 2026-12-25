# Spatial stability and reversible focus

**Status: landed, 2026-12-24.** D1 to D4 are built and verified across
`scenograph`, `scenomise`, and `scenery`; consumer caller wiring in
`graphshell` (`cartography`) is part of the
[shared view plan](2026-12-25_shared_view_plan.md) (its D8 and V6).

Growing a scene by adding neighbors or unfolding a group should disturb as
few existing placements as possible, keeping full rearrangement explicit.
Temporarily gathering a target's neighborhood for comparison should leave
saved seeds and durable holds untouched, restoring unmanipulated items on
exit while committing deliberate moves cleanly into the base layout.

## Decisions

- **D1. Scope in Scenograph (Mark, 2026-12-24).** New.
  “Go ahead. I accept the recommendations.” Chosen option: “Plan Findings
  1 + 4 together in `scenograph` (Recommended): Write one dated
  `design_docs/` plan for incremental low-displacement placement and
  reversible `FocusSession<OccurrenceKey>`, leaving 2, 3, and 5 for
  separate repo sessions.”

  Links: area The stack · draws on scenograph-engine D1, scenograph-engine D3, scenograph-engine D4, occurrence-pins D1 · summary Incremental low-displacement placement and view-ephemeral reversible focus are planned together in Scenograph

- **D2. Displacement penalty on seeded items (Mark, 2026-12-24).** New.
  Returned after checking F23 and F45
  (`graphshell/design_docs/graphshell_docs/implementation_strategy/2026-10-28_dynamics_grammar_plan.md`).
  Answer: “the recommendation.” Chosen option: “Preserve F45 on
  `Hold::Anchored`, and apply `DisplacementPenalty` to existing
  `Hold::Seeded` items in incremental operations (`relax_incremental`)
  (Recommended)”. Fresh `relax` keeps `Hold::Seeded` untethered and
  `Hold::Anchored` returning strictly home (`0.0` drift); incremental
  neighbor insertion, fold expansion, and focus-exit collision resolution
  penalize movement of existing `Hold::Seeded` items from their pre-edit
  coordinates so they shift only as needed and retain the resulting
  positions.

  Links: area The stack · draws on spatial-stability D1, scenograph-engine D3 · summary Preserve anchored return-home at rest while penalizing displacement of existing seeded items during incremental edits

- **D3. Focus-exit commit and return collisions (Mark, 2026-12-24).** New.
  “Go ahead. I accept the recommendations.” Chosen option: “Commit focus
  drags as unpinned base coordinates on `OccurrenceKey` and resolve return
  overlaps via incremental relaxation (Recommended)”. `FocusSession` lives
  outside `SeedBook` so user seed checkpoints survive intact; untouched
  items return to `pre_focus_home` (`0.0` drift outside local collision
  resolution), colliding returnees nudge locally via `relax_incremental`,
  and durable pins remain explicit commands under `occurrence-pins D1` and
  `D2`.

  Links: area The stack · draws on spatial-stability D1, spatial-stability D2, occurrence-pins D1, occurrence-pins D2 · summary Focus drags commit unpinned per occurrence outside SeedBook and resolve return collisions incrementally

- **D4. Folded neighbors during Focus (Mark, 2026-12-24).** New.
  “Go ahead. I accept the recommendations.” Chosen option: “Pull the
  fold's visible stand-in as a unit, unfolding in place only on explicit
  expand (Recommended)”. Active folds keep their membership and two-member
  minimum (`sceno::Fold`) throughout Focus; expanding a fold inside or
  outside Focus uses directional corridor clearance.

  Links: area The stack · draws on spatial-stability D1, spatial-stability D2 · summary Focus pulls an enclosing fold's stand-in as a unit and unfolds in place only on explicit expand

## Module boundaries and ownership

This plan aligns with the crate boundaries in the
[Scenograph engine plan](2026-12-19_scenograph_engine_plan.md) and the
qualified occurrence identity in the
[occurrence pins plan](2026-12-21_occurrence_pins_plan.md). Scenograph
takes zero dependencies on Graphshell, Cambium, or Inker.

| Crate or caller | Responsibility |
| --- | --- |
| `sceno` | `Hold` (`Seeded`, `Anchored`, `Pinned`) and `Fold` invariants unchanged on the wire. Zero transient focus fields enter `Score`, `Scene`, or WIT snapshots. |
| `scenograph` | Stable qualified `OccurrenceKey`, `PinScope`, `ScopedPinBook`, and user-configurable `IncrementalPlacementSettings`, `DisplacementPenalty`, and `FocusSettings` in [spatial.rs](../../../crates/scenograph/src/spatial.rs) (TOML-serializable where authored, following family data format rules). `AttentionBook<K>` supplies `Forward`, `Retained`, `Suggestion`, and `Ambient` states; `SeedBook<K>` stays dedicated to explicit user seed checkpoints. |
| `scenomise` | `incremental` placement solvers (`place_neighbors`, `unfold_corridor`) in [incremental.rs](../../../crates/scenomise/src/incremental.rs) and `relax_incremental` in [relax.rs](../../../crates/scenomise/src/relax.rs), plus `ProjectionCompiler::refresh_incremental` in [projection.rs](../../../crates/scenomise/src/projection.rs) and `HostDatasetV1::refresh_incremental` in [host_dataset.rs](../../../crates/scenomise/src/host_dataset.rs). Full fresh `solve`, `compile`, and `relax` remain explicit operations. |
| `scenotime`, `scenery`, `sceneshifter` | View-ephemeral `FocusSession<OccurrenceKey>` state machine, focus slot ring packing, corridor expand and fold undo integration in [focus.rs](../../../crates/scenery/src/focus.rs), `ReturnMotion` ([return_motion.rs](../../../crates/scenotime/src/return_motion.rs)) exit trajectories (single-tick settle under `reduced_motion`), and optional Seiche transient body target binding. |
| Host caller (`cartography` and peers) | Supplies domain neighborhood candidates (link hops by edge family, structural and content affinity scores from `cartography/src/canvas/strategy/affinity.rs`, and active `FoldRecord` projections), permitted arrangement actions, and explicit pin or fold commands. |

## Data structures and transformations

Code samples below are illustrative, not compile-ready.

### 1. Incremental placement and seeded displacement penalties

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorridorAxes {
    Cardinal4,
    Octant8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DisplacementPenalty {
    pub prior_tether: f32,
    pub static_deadzone: f32,
    pub active_horizon: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IncrementalPlacementSettings {
    pub candidate_sectors: u8,
    pub corridor_axes: CorridorAxes,
    pub crossing_weight: f32,
    pub penalty: DisplacementPenalty,
    pub relaxation: Relaxation,
}
```

- **Role preservation (`D2`).** Plain `relax`, `relax_holding`, and
  `relax_roles` keep their exact current semantics: `Hold::Pinned` never
  integrates, `Hold::Anchored` pulls during simulation and finishes at
  `anchors[index]` (`0.0` drift per F45), and `Hold::Seeded` moves freely.
- **`relax_incremental(scene, roles, fresh_instances, settings)`.**
  Operates over an existing placed `Scene` plus newly inserted or unfolded
  `fresh_instances`:
  1. Compute the union bounding region of `fresh_instances` inflated by
     `settings.penalty.active_horizon` times local item clearance.
  2. Existing `Hold::Seeded` instances outside that horizon are held fixed
     for the pass (`0.0` drift).
  3. Existing `Hold::Seeded` instances inside the horizon receive a
     restoring pull `(prior_pos - pos) * settings.penalty.prior_tether`,
     and remain at rest on any step whose net force magnitude falls below
     `settings.penalty.static_deadzone`. Unlike `Hold::Anchored`, they
     keep their final displaced coordinates when the pass finishes.
  4. `Hold::Pinned` instances never move; `Hold::Anchored` instances still
     return strictly home at termination per F45; `fresh_instances` relax
     without `prior_tether`.
- **Neighbor insertion (`place_neighbors`).**
  Given a parent `anchor` instance and `k` new neighbor items:
  1. Sample `candidate_sectors` angular wedges around `anchor` at radial
     clearance `r = parent_clearance + max_child_clearance + gap`.
  2. Score each wedge by `overlap_area + tether_cost + crossing_weight * incident_crossings`
     against existing `placed_bounds` and routed segments within `2.0 * r`.
  3. Fan the `k` items across the minimum-cost contiguous arc and run
     `relax_incremental` with `fresh_instances` set to the `k` new items.
- **In-place fold expansion (`unfold_corridor`).**
  Given an expanding `Fold` (anchored at its `StandIn::Member` position or
  `StandIn::Summary` centroid):
  1. Pack the revealed `fold.hidden()` footprints into a local expansion
     box `E` centered on or adjacent to the stand-in.
  2. For each unit direction `u` in `corridor_axes`, sweep `E` along `u`
     and sum obstacle cost across non-member instances intersecting the
     swept corridor (`1.0` per `Hold::Seeded` item scaled by footprint
     overlap, `1.0 + prior_tether` per `Hold::Anchored` item, and
     `f32::INFINITY` if any `Hold::Pinned` item blocks the required shift).
  3. Select the minimum-cost finite direction `u*`, translate corridor
     obstacles along `u*` by the minimum clearance delta, place revealed
     members in `E`, and finish with `relax_incremental`. If pins block
     every axis, omit the rigid corridor shift and pack revealed members
     into the nearest free pockets around the pins via `relax_incremental`.
- **Incremental projection refresh.**
  In [projection/compilation.rs](../../../crates/scenomise/src/projection/compilation.rs),
  when `Score` arrangement, frame, and surviving occurrence keys match
  `previous` on a free or seeded arrangement while a strict superset (or
  fold-state change) adds occurrences, seed surviving occurrences from
  their `previous` coordinates and route new occurrences through
  `place_neighbors` or `unfold_corridor` rather than discarding the prior
  scene. Explicit full rearrangement (`solve` without `previous`, or host
  `reseed`) bypasses incremental seeding and computes a fresh layout.

### 2. View-ephemeral reversible spatial focus

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FocusSettings {
    pub ring_gap: f32,
    pub ambient_parting_margin: f32,
    pub max_pulled: usize,
    pub min_affinity: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FocusReason {
    DirectRelation { family: Option<String> },
    Affinity { score: f32 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct FocusPull {
    pub reason: FocusReason,
    pub slot: Vec2,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FocusTouch {
    Untouched,
    Dragged(Vec2),
    Pinned { at: Vec2, scope: PinScope },
    Linked,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FocusSession<K: Ord> {
    pub roots: BTreeSet<K>,
    pub pulled: BTreeMap<K, FocusPull>,
    pub parted_ambient: BTreeSet<K>,
    pub pre_focus_home: BTreeMap<K, Vec2>,
    pub touches: BTreeMap<K, FocusTouch>,
}
```

- **Entry.** Focusing one or more `roots` (keyed by `OccurrenceKey`):
  1. Resolve candidate neighbors supplied by the host up to `max_pulled`
     (direct relations and pairs at or above `min_affinity`).
  2. Apply `D4` to folded candidates: if a candidate occurrence is hidden
     by an active `Fold`, redirect the pull to that fold's visible
     stand-in occurrence as a single unit (deduplicating multiple hidden
     members of the same fold). Never split or invalidate an active fold
     on Focus entry.
  3. Record current base coordinates of all `roots`, `pulled`, and nearby
     `Ambient` occurrences in `pre_focus_home` without touching
     `SeedBook`, `Score::holds`, or durable view state.
  4. Update `AttentionBook` (`roots` as `Forward`, `pulled` as
     `Suggestion` until selected, unpulled items as `Ambient`), compute
     transient focus ring slots around the `roots` centroid, and part
     overlapping `Ambient` items outward by `ambient_parting_margin` using
     corridor/local separation (marked `FocusTouch::Untouched`).
- **Manipulation inside Focus.**
  - Inspecting, hovering, or panning camera view leaves `touches` at
    `Untouched`.
  - Dragging a pulled or focal occurrence on permitted free axes records
    `FocusTouch::Dragged(world_pos)`. On arrangements with encoded axes
    (`PhysicsBoard::encoded_axes`), drag projection honors the encoded
    axis lock or refuses disallowed drags through `PermittedActions`.
  - Explicit pin commands record `FocusTouch::Pinned { at, scope }` under
    the `occurrence-pins D1` and `D2` rules (`Occurrence` vs `Source`).
  - Explicitly expanding a pulled fold stand-in inside Focus runs
    `unfold_corridor` (`D4`), promotes revealed members into the active
    session, and records the fold removal in the host's fold undo stack.
- **Exit and collision resolution (`D3`).**
  1. Restore every `FocusTouch::Untouched` occurrence in `pre_focus_home`
     to its exact saved `pre_focus_home` coordinate in a staging scene.
  2. Apply `FocusTouch::Pinned` entries to `Score::holds` (per
     `occurrence-pins` precedence) and place `FocusTouch::Dragged` and
     `Linked` entries at their committed base coordinates as unpinned
     `Hold::Seeded` items.
  3. If any committed occurrence overlaps a restored `Untouched`
     occurrence (because the user parked an item on space temporarily
     vacated during Focus), run `relax_incremental` with the committed
     occurrences held at their chosen drop points and nearby restored
     items subject to `DisplacementPenalty`. Distant `Untouched` items
     outside `active_horizon` finish with `0.0` net drift from
     `pre_focus_home`.
  4. Drive visual exit interpolation through `ReturnMotion`
     ([return_motion.rs](../../../crates/scenotime/src/return_motion.rs)),
     settling in one tick when `reduced_motion` is active.

## Invariants

1. **Contract purity.** `sceno::Score`, `sceno::Scene`, and WIT scene
   conversions carry zero transient focus state. An enter-then-exit Focus
   cycle with zero `Dragged`, `Pinned`, or `Linked` touches produces
   byte-identical `Score`, `SeedBook`, `FoldRecord` list, and base `Scene`
   coordinates (`0.0` residual drift across every item).
2. **F45 preservation.** Every existing `Hold::Anchored` test in
   [relax/tests.rs](../../../crates/scenomise/src/relax/tests.rs) passes
   unchanged (`0.0` post-relax drift on anchored items in plain `relax`
   and `relax_incremental`).
3. **Seed checkpoint isolation.** `Canvas::set_seed` and `reset_to_seed`
   (`SeedBook`) survive any number of Focus entries, drags, and exits
   without overwrite.
4. **Fold validity.** Focus entry, manipulation, and exit never produce a
   `Fold` with fewer than two members, duplicate members, or overlapping
   fold ownership ([fold.rs](../../../crates/sceno/src/fold.rs)).
5. **Multi-occurrence isolation.** Focusing, dragging, or incrementally
   nudging one occurrence of a repeated `SourceRef` leaves sibling
   occurrences of the same source in place unless a source-wide pin
   (`occurrence-pins D1, D2`) governs them.
6. **Determinism.** `place_neighbors`, `unfold_corridor`,
   `relax_incremental`, and `FocusSession` exit resolution are strictly
   deterministic across runs (`BTreeMap`/`BTreeSet` iteration and
   `sceno`/portable math, zero hash-order iteration).

## Feature targets and done-conditions

These describe the completed boundary, not a build order.

| Target | Done when |
| --- | --- |
| Seeded incremental relaxation | `relax_incremental` and configurable `DisplacementPenalty` land in `scenomise` with all existing F45 `Hold::Anchored` and `Hold::Pinned` tests in `relax/tests.rs` green. Existing `Hold::Seeded` items outside `active_horizon` have `0.0` drift; items inside `active_horizon` resist movement proportionally to `prior_tether` and `static_deadzone`, retain their shifted positions without snapping back, and replay bit-identically across repeated runs. |
| Neighbor insertion and corridor unfold | `place_neighbors` and `unfold_corridor` replace fixed `(+12, +12)` neighbor seeding and bare fold removal while keeping explicit full rearrangement (`solve` / `reseed`) intact. On deterministic 100-item and 1,000-item graph fixtures, adding 1 to 8 neighbors displaces at most 25% of existing unpinned items by more than `1.0 px` (measured against the >90% baseline of unpenalized global settle), unfolding a group displaces at most 45% of existing unpinned items, all placed footprints clear non-linked obstacles, and edge-crossing ratios against fresh global `solve` are recorded in the plan's receipt archive. |
| Reversible focus session | `FocusSession<OccurrenceKey>` enters, pulls direct-link and affinity neighbors, parts overlapping ambient items, and exits through `ReturnMotion` (1 tick under `reduced_motion`). An untouched enter/pan/exit cycle leaves `Score`, `SeedBook`, `Fold` state, and every item's base coordinates bit-identical (`0.0` drift). Deliberately dragging an item onto a vacated `pre_focus_home` slot commits the dragged occurrence unpinned, nudges only the colliding returnees via `relax_incremental`, leaves distant untouched items at `0.0` drift, and preserves saved `SeedBook` checkpoints. |
| Fold and multi-occurrence composition | Focusing a target whose neighbor sits inside an active `Fold` pulls the fold's visible stand-in once without exposing hidden members or violating `Scene::validate_folds`. Explicitly expanding that stand-in inside Focus runs `unfold_corridor` and integrates cleanly with fold undo. In a two-occurrence fixture of one `SourceRef`, focusing and dragging occurrence A leaves occurrence B at its base coordinate, and explicit occurrence versus source pins inside Focus obey `occurrence-pins D1` and `D2`. |

## Findings

**2026-12-24.** Checked headless relaxation in
[relax.rs](../../../crates/scenomise/src/relax.rs) and
[relax/tests.rs](../../../crates/scenomise/src/relax/tests.rs). Lines 239
to 243 reset non-pinned `Hold::Anchored` items to `anchors[index]` after
the iteration loop, pinned by `seeded_items_relax_and_anchored_items_end_home`,
`per_item_roles_override_the_recipe_role`, and
`an_anchored_arrangement_holds_its_shape` under Graphshell F44 and F45
(`graphshell/design_docs/graphshell_docs/implementation_strategy/2026-10-28_dynamics_grammar_plan.md`).
`Hold::Seeded` (the canvas default under F23) currently receives zero
restoring tether in `relax_roles`.

**2026-12-24.** Checked projection reuse, neighbor spawning, and fold
expansion. [projection/compilation.rs](../../../crates/scenomise/src/projection/compilation.rs)
reuses `previous.scene` only when `old.score.items == score.items` (or
equal-length subdivision representation updates). In Cartography,
`Canvas::mint_node_as_with_transition`
(`graphshell/host/crates/canvas/cartography/src/canvas/input.rs`) seeds
every new neighbor at `(anchor.x + 12.0, anchor.y + 12.0)` followed by
`settle_physics(SETTLE_TICKS)`, and `Canvas::expand_fold`
(`graphshell/host/crates/canvas/cartography/src/canvas/folds.rs`) removes
the `FoldRecord` without clearing space around `FoldProjection::stand_in`
or `summary_center`
(`graphshell/host/crates/canvas/cartography/src/canvas/fold_projection.rs`).

**2026-12-24.** Checked existing focus, seed, attention, and return
primitives. [seed.rs](../../../crates/scenograph/src/seed.rs) (`SeedBook<K>`)
stores one `Option<BTreeMap<K, Vec2>>` backing explicit user seed
checkpoints (`Canvas::set_seed` and `reset_to_seed` in
`graphshell/host/crates/canvas/cartography/src/canvas/attention.rs`), so
repurposing `SeedBook` for temporary focus would destroy saved seeds.
[attention.rs](../../../crates/scenograph/src/attention.rs) (`AttentionBook<K>`)
already models `Forward`, `Retained`, `Suggestion`, and `Ambient`,
[return_motion.rs](../../../crates/scenotime/src/return_motion.rs)
(`ReturnMotion`) already provides deterministic spring settle with
single-tick `reduced_motion` handling, and
`graphshell/host/crates/canvas/cartography/src/canvas/strategy/affinity.rs`
already computes structural and content affinity pairs.

**2026-12-24.** During 1,000-item incremental relaxation benchmarking in
[relax.rs](../../../crates/scenomise/src/relax.rs), uncapped inverse-square
pair repulsion (`settings.repulsion * touching / (distance * distance)`)
exhibited a discontinuity between `distance < 1e-4` (`900.0`) and distances
just above `1e-4` (`~1.5e12`), overflowing `f32` under dense multi-node fan
insertion. Capping `push` at `settings.repulsion * touching` with
`libm::hypotf` keeps all 13 pre-existing relaxation tests unchanged while
eliminating non-finite trajectories. Skipping soft `1.45 * touching` halo
repulsion between pairs of undisturbed, non-overlapping existing items inside
`active_horizon` and letting pinched non-pinned, non-anchored `Hold::Seeded`
neighbors yield locally after 24 passes in
[relax/geometry.rs](../../../crates/scenomise/src/relax/geometry.rs) kept
neighbor-insertion displacement to `0.0%` to `3.0%` and 8-member group unfold
displacement to `0.7%` to `4.3%` with `0` non-linked overlaps on 100-item and
1,000-item fixtures
([receipts](../../archive_docs/receipts/2026-12-24_spatial_stability_plan_receipts.md)).

## Progress

- **2026-12-24.** Recorded scope, seeded displacement penalty, focus-exit
  commit, and folded-neighbor decisions (D1 to D4), architecture,
  invariants, and done-conditions.
- **2026-12-24.** Landed `OccurrenceKey`, `PinScope`, `ScopedPinBook`,
  `CorridorAxes`, `DisplacementPenalty`, `IncrementalPlacementSettings`, and
  `FocusSettings` in `scenograph` ([spatial.rs](../../../crates/scenograph/src/spatial.rs)),
  leaving `sceno` wire types untouched.
- **2026-12-24.** Landed `relax_incremental`, `place_neighbors`,
  `unfold_corridor`, `count_non_linked_overlaps`, `count_edge_crossings`,
  `ProjectionCompiler::refresh_incremental`, and
  `HostDatasetV1::refresh_incremental` in `scenomise`
  ([relax.rs](../../../crates/scenomise/src/relax.rs),
  [incremental.rs](../../../crates/scenomise/src/incremental.rs)), verified on
  100-item and 1,000-item deterministic fixtures.
- **2026-12-24.** Landed `FocusSession<K>`, `FocusExitMotion<K>` over
  `scenotime::ReturnMotion`, in-focus `expand_fold_in_focus` / `undo_fold`, and
  scoped occurrence-pin helpers in `scenery`
  ([focus.rs](../../../crates/scenery/src/focus.rs)), passing all workspace
  tests, `wasm32-unknown-unknown`, `wasm32-wasip2`, clippy, and convergence
  gates.
