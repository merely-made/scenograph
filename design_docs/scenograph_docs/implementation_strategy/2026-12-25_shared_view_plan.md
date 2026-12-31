# The shared view: scenery and sceneshifter

**Status: landed, 2026-12-28.** D1 to D15 are settled. V1 to V3 and V5
are built in `scenery`. V4's card callers now use `sceneshifter` through
Cartography's `CardMotion`. The old board name is gone. Cambium and its four
matching wheel handlers landed together. The native reader tests and web
app build in Turnstone, and Woodshed's Stage tests, passed on published
dependencies. Isocosm's world viewer and Mesocosm minimap use the shared
fits. Mere-view now presents the solved scene directly. Map uses mounted
occurrences, incremental placement, single-body summaries and reversible
focus. Both detail modes met the large-map limits after integration
with adaptive Map. Native offscreen and headless Chrome scale comparisons
passed, including Turnstone's merged focus and Map detail controls.
All eight swatch repositories have focused checks. Portable intake,
saved faces and board keyboard focus pass on the integrated hosts.
A Windows device test embeds the saved view in a Genet document inside
another scene and withdraws it after display. The host comparisons use
Windows offscreen and headless Chrome. The wider Rootstock library
rerun passed. The earlier Isocosm simulation failures are outside the
view checks.
Evidence is in the
[receipts](../../archive_docs/receipts/2026-12-25_shared_view_plan_receipts.md).

**Planned follow-up.** [Spatial stability D5 and D6](2026-12-24_spatial_stability_plan.md#decisions)
extend D8 with temporary appearances, placement choices and composable
Focus. The earlier results cover today's view. The extra checks below
remain open.

A placed scene should be shown, moved through and clicked the same way in
every application, with one computation deciding where an item is painted,
where it is clicked and what a screen reader is told. This plan builds the
runtime that the [engine plan](2026-12-19_scenograph_engine_plan.md) assigns to
`scenery` and `sceneshifter` (its D1 to D4) and moves every application that
draws a scene onto it. The engine plan's done-conditions table stays the
authority for the finished boundary.

## Decisions

Quoted options are as shown to Mark. D13 to D15 record his combined reply:
“Take the recommendations on intake and saved faces, leave linked-card
clearance as is, and keep going.”

- **D1. Map is a scene (Mark, 2026-12-25).** Refines scenograph-engine D1.
  “Map becomes a scene (Recommended). Cartography keeps a scene of item ids,
  patched as the graph changes, and only its edge translates to graph nodes.
  The same page can appear twice with its own size, mark and click area, as
  the plan's done-table asks. Largest migration, and the 8 ms limit has to be
  re-proved.” The other option gave `scenery` a generic key and left Map on
  graph nodes.

  Links: area The stack · draws on scenograph-engine D1 · summary Cartography keeps a patched scene of instance ids and translates to graph nodes only at its edge

- **D2. Focus across a rebuilt remote scene (Mark, 2026-12-25).** New.
  “Keep it when unambiguous (Recommended). Selection and focus carry over only
  if the source appears exactly once both before and after. Otherwise they
  clear. Needs no format change, and can't jump to the wrong copy.”

  Links: area The stack · draws on scenograph-engine D1, occurrence-pins D1 · summary Remote selection and focus survive a new epoch only for a source that occurs exactly once on both sides

- **D3. Terrain (Mark, 2026-12-25).** New.
  “Interface plus test terrain (Recommended). Build the renderer interface,
  card placement, depth order and click handling in scenery, and prove hiding
  with a simple test height field. Real isometer terrain stays with the depth
  plan and plugs into the same interface.”

  Links: area The stack · draws on scenograph-engine D1 · summary scenery owns the spatial renderer interface and proves occlusion on a test height field

- **D4. Live content (Mark, 2026-12-25).** Refines scenograph-engine D2.
  “The host decides (Recommended). scenery reports the item and its slot, and
  the host answers with content or a refusal. scenery drops the pixels and
  input of anything refused, and enforces a nesting limit you can set. No
  format change. P5 and P6 stay in the hosting plan and can feed the same slot
  later.”

  Links: area The stack · draws on scenograph-engine D2 · summary The host answers each slot with content or a refusal and scenery enforces refusal and a nesting limit

- **D5. Stacking (Mark, 2026-12-25).** New.
  “Depth decides both (Recommended). Each item paints as one unit (body,
  content, face, pin), back to front, and the click goes to the topmost
  painted item. Overlaps look right when tilted. It needs more paint layers
  where items with content overlap, so its cost gets measured against the 8 ms
  limit.”

  Links: area The stack · draws on scenograph-engine D1 · summary One order decides both paint and picking and an item paints as one unit

- **D6. Gestures (Mark, 2026-12-25).** New.
  “scenery, with settings (Recommended). One gesture handler with configurable
  buttons, keys, touch rules and distances. It returns requests such as
  select, move or pan, and the host decides which to allow. Map's current
  bindings become the default, and boards and swatches get the same
  behaviour.”

  Links: area The stack · draws on scenograph-engine D1 · summary scenery owns one configurable gesture handler that returns requests for the host to allow

- **D7. Which applications move (Mark, 2026-12-25).** New.
  “Every app that draws a scene (Recommended). The four, plus Turnstone's web
  product and practice views, Woodshed's Stage, isocosm's world viewer,
  Mesocosm's scene leaf, Knot's recipe scenes and Cleromancy's ambient scene.
  Removes the duplicate view math across the family, in line with your
  no-app-local-copies rule.” The four are Turnstone Map, remote boards,
  Mere-view and Cambium swatches.

  Links: area The stack · draws on scenograph-engine D1, scenograph-engine D4 · summary Every family application that draws a scene moves onto scenery

- **D8. Stability wiring in Map (Mark, 2026-12-25).** New.
  “Include it (Recommended). Map gets small-movement placement for new
  neighbours, room made for opened folds, and reversible focus while its
  positions are already being reworked. Adds that plan's Map behaviour and
  tests to this task.”

  Links: area The stack · draws on spatial-stability D1, spatial-stability D2, spatial-stability D3, spatial-stability D4 · summary Map takes up incremental placement, fold corridors and reversible focus as part of the shared view move

- **D9. Collapsed summaries in Map (Mark, 2026-12-26).** Refines D8.
  “One body for the summary (Recommended). Match remote boards and focus;
  hidden members stop exerting separate forces.” Expansion still uses the
  corridor solver.

  Links: area The stack · draws on shared-view D8, spatial-stability D4 · summary A collapsed Map summary moves as one body carrying its hidden members

- **D10. Swatch wheel anchor (Mark, 2026-12-26).** Refines D6 and D7.
  “Include the anchor in Zoom (Recommended). Update matching callers and have
  each host apply its limits with scenery’s shared camera.” The anchor is in
  the swatch's inner frame, before pan and zoom. The host passes the zoom it
  accepted, including any rounding, to the shared camera.

  Links: area The stack · draws on shared-view D6, shared-view D7 · summary Swatch Zoom carries the pointer anchor and each host applies its accepted zoom with the shared camera

- **D11. Map focus commands (Mark, 2026-12-27).** Refines D8.
  “Add “Focus neighbors” / “Leave focus” beside Fit selection. Keep fitting
  and existing shortcuts unchanged. (Recommended)”

  Links: area The stack · draws on shared-view D8 · summary Enter or leave neighborhood focus beside Fit selection without changing fit or key bindings

- **D12. Recompile during Map focus (Mark, 2026-12-27).** Refines D8.
  “Keep focus on surviving qualified roots, use the new homes on exit,
  and end focus if the root disappears. (Recommended)”

  Links: area The stack · draws on shared-view D1, shared-view D8, spatial-stability D3 · summary Rebind focus by qualified root and return to the new homes

- **D13. Intake (Mark, 2026-12-28).** Refines D8.
  “For an unrelated arrival, place only the newcomer around fixed existing
  bodies. Keep incremental movement for actual new neighbors. (Recommended)”
  A fallback placement centre is not an edge. In a mixed batch the
  unrelated group cannot disturb the result of the linked edit.

  Links: area The stack · draws on shared-view D8, spatial-stability D2 · summary Unrelated arrivals place around fixed existing bodies without changing durable holds

- **D14. Saved faces (Mark, 2026-12-28).** Refines D7.
  “Keep the saved choice. Draw available faces through Cartography and
  leave the body bare when an asset or custom provider is absent. (Recommended)”

  Links: area The stack · draws on shared-view D5, shared-view D7 · summary Mere-view retains the saved face and paints only available content through Cartography

- **D15. Clearance (Mark, 2026-12-28).** Applies D8.
  “leave linked-card clearance as is”. Non-linked obstacles must clear;
  directly linked pairs remain exempt.

  Links: area The stack · draws on shared-view D8, spatial-stability D2 · summary Preserve the non-linked clearance contract and linked-pair exemption

### Settled from standing rules, open to rejection

These were not asked. Each follows a rule already on record.

| Choice | Rule it follows |
| --- | --- |
| `scenery` emits `paint_list_api::PaintCmd` directly and defines no paint format of its own. | Engine plan, “Use the existing Netrender paint vocabulary for marks”. |
| `sceneshifter` depends on Seiche. Seiche's body key is a petgraph `NodeIndex`, unrelated to a graph node, so the adapter assigns its own and lets a caller supply them. | scenograph-engine D3. Seiche sorts by index and seeds one law from it, so Map's recorded layouts hold only if Map keeps its indices. |
| Callers pass forces as Seiche's `ForceSetDescriptor`. The dynamics catalogue and action permissions stay with callers. | scenograph-engine D3, “Graphshell supplies graph-specific inputs”. |
| One fit function with settings. Each surface's present fit becomes a named preset, so no surface reframes by moving. | Configurable settings over hardcoded defaults. |
| Compiled local scenes carry selection across a recompile by `OccurrenceKey`. D2 covers scenes that arrive without one. | Engine plan, “Rebind across a recompile by qualified occurrence identity where it survives”. |

## Module boundaries

`scenery` keeps small modules that can each be used and tested alone.

| Module | Holds | Feature |
| --- | --- | --- |
| `camera` | `Camera`, projection and inverse, zoom about a point, pan, orbit, glide, limits, `SavedView` | always |
| `fit` | `FitSettings`, presets, `fit` | always |
| `unit` | World-space centres, fractional coordinates and the two-axis leaf under a camera | always |
| `geometry` | One projected record per item, ground and upright | always |
| `order` | `StackRule`, `StackKey` | always |
| `cull` | Visible instances for a viewport | always |
| `choice` | Representation choice with hysteresis, seat assignment within a budget | always |
| `labels` | Candidate sides, priority, budget, obstacles, truncation request | always |
| `links` | Attachment points, parallel offsets, self-links, distance to a link | always |
| `hit` | `HitIndex`, `pick`, `traverse` | always |
| `slots` | `ContentKey`, `BindingGeneration`, `SlotAnswer`, nesting limit | always |
| `carry` | Identity across epochs and recompiles | always |
| `gesture` | `GestureSettings`, `Gestures`, `ViewRequest` | always |
| `view` | `SceneView`, `PresentedFrame`, `FrameStamp` | always |
| `paint` | Standard marks, links, regions, labels to `PaintCmd` | `paint` (default) |
| `spatial` | `SpatialRenderer`, `HeightField` | `spatial` |
| `focus` | Existing `FocusSession`; the only module that needs `scenomise` | `focus` (default) |

`sceneshifter` holds `bodies` (instance to body), `roles`, `sampler`,
`drag` and `rest`. It depends on `sceno`, `scenotime`, `scenery` with default
features off, and Seiche.

| Repository | Keeps |
| --- | --- |
| Graphshell, Cartography | Graph walks, looks, faces, signals, the node table, the dynamics catalogue, permissions, persistence |
| Graphshell, `graphshell-host` | Admission of remote scenes, resolving a slot's live reference |
| Cambium | Controls, focus traversal, accessibility publication, platform events, producer leases |
| Applications | Which scene to show, which requests to allow |

Edges added: `scenery` to `netrender.git` (`paint_list_api`, optional) and
`sceneshifter` to `seiche.git`. Neither closes a repository cycle.

## Data structures

Illustrative, not compile-ready.

### Identity and frames

```rust
pub struct ViewId(pub u64);            // one mount lifetime
pub struct FrameId(pub u64);
pub struct ItemRef { pub view: ViewId, pub epoch: SceneEpoch, pub instance: InstanceId }
pub struct FrameStamp { pub view: ViewId, pub epoch: SceneEpoch, pub revision: Revision, pub frame: FrameId }

pub struct ViewInput<'a> {
    pub epoch: SceneEpoch, pub revision: Revision,
    pub tables: &'a SceneTables,
    pub marks: &'a dyn MarkSource,      // NodeMark and link mark by instance
    pub motion: Option<&'a dyn PositionSource>,
    pub lift: Option<&'a dyn LiftSource>,
    pub changes: SceneChanges,          // All, or the instances and links touched
}

pub struct PresentedFrame {
    pub stamp: FrameStamp,
    pub layers: Vec<Layer>,             // Marks(range of commands) | Content(SlotIx)
    pub commands: PaintList,
    pub slots: Vec<Slot>,
    pub semantics: Vec<SemanticItem>,
    pub next_wake: Option<Wake>,
}
```

`SceneView` owns the camera, the per-item records and the hit index.
`SceneView::present(input, size, settings)` returns a `PresentedFrame`.
`SceneView::pick(stamp, point)` answers only for the frame it last presented.

### One projected record

```rust
pub struct ItemGeometry {
    pub instance: InstanceId,
    pub ground: Vec2,                   // sampled position in world units
    pub lift: f32,                      // view lift, never elevation
    pub to_screen: Affine2,             // local shape to screen
    pub stance: Stance,                 // Ground | Upright
    pub sizing: Sizing,                 // World | Screen
    pub body: Outline,                  // painted silhouette, local units
    pub hit: Outline,                   // `item.hit`, else the painted body
    pub bounds: Rect,                   // screen bounds of `body`
    pub key: StackKey,
}
```

Paint, picking, link ends, label obstacles and accessibility bounds all read
this record. None of them computes a position again.

### Focus appearances and styles

Proposed extension for [composable Focus](2026-12-24_spatial_stability_plan.md#composable-focus).
Keep selection scaling usable without the optional `focus` feature.
Pass resolved scale and style values into the view. Only the placement
integration needs `scenomise`. The host owns CSS, theme resolution,
permitted content and authoring.

Illustrative Rust for the identity change, extending the existing
[references](../../../crates/scenery/src/refs.rs). A comparison is a
gesture target in its own right.

```rust
pub enum Origin { Item(ItemRef), Fold(FoldRef) }
pub enum AppearanceRef {
    Base(Origin),
    Comparison { origin: Origin, session: u64, generation: u64, slot: u32 },
}
```

- Project the base first. Choose detail using those bounds and the
  permitted budget. Keep detail history per appearance while a comparison
  exists. Today's `Choices` keys by instance. Reusing that key for both
  pictures would let one change the other's detail.
- Derive one final geometry per appearance. Apply scale once about its
  projected centre. Preserve the camera, solver footprint and original
  allocation. Invalidate old and new bounds, dependent links and labels.
  Resolve exact stack ties by stable appearance order for paint and pick.
  Transform input through the same record. A fading trace adds no hit area.
- Address capture, traversal, semantics and local drags by appearance.
  Give the comparison its own accessibility key for its lifetime.
  Revalidate the origin in the current frame for commands such as
  **Move here**. Use the fold reference for a summary. Never borrow a
  hidden member's identity or duplicate a live input lease. On refusal
  remove all withdrawn content and use only an allowed fallback.
- On removal, dismissal or rebind, end stale captures once and retire the
  old handles. Carry qualified roots per D12, applying D2 for remote
  ambiguity. Use current homes. Keep all effects, motion samples and
  comparison drags out of scene revisions, physics targets, pins and seeds.
  Schedule wakes only for active changes and pending expirations.

### Camera and fit

```rust
pub struct Camera { pub offset: Vec2, pub zoom: f32, pub yaw: f32, pub tilt: f32 }
pub struct CameraLimits { pub zoom: (f32, f32), pub tilt: (f32, f32), pub smallest_fit: f32 }
pub struct FitSettings {
    pub extent: FitExtent,              // Centres | Bodies | SceneBounds
    pub insets: Insets, pub inset_space: InsetSpace,   // Screen | World
    pub scale: (Option<f32>, Option<f32>),
    pub align: (Align, Align),
    pub follow_camera: bool,            // fit what yaw and tilt show
}
```

| Preset | Settings |
| --- | --- |
| `map` | Centres, 160 world units each side, zoom 0.001 to 8, centred, follows the camera |
| `board` | Scene bounds, the caller's screen insets, scale at most 1, centred across, top aligned |
| `swatch` | None at first paint: the swatch builds its scene in leaf pixels, so zoom 1 is the present picture (F15). Asked to fit: bodies, the leaf's inset, no upper limit, centred |

`SavedView { version, camera, size }` stores yaw and tilt beside offset and
zoom. A saved map without them opens at yaw 0 and tilt 1, as it does today.
The size lets a view reopen on the same world point in a different pane.

### Order

```rust
pub enum StackRule { Authored, Depth }
pub struct StackKey { pub layer: i16, pub depth: i32, pub order: i32, pub instance: u32 }
```

Compared field by field. `Authored` leaves `depth` at 0, which makes the order
the one `SceneTables::pick` already uses. `Depth` fills it with the rounded
rotated depth Cartography uses now. Map selects `Depth`; boards and swatches
select `Authored` while flat and `Depth` once tilted. Both are settings.

An item's stem, body, content, face, label chip and pin mark are one unit.
Runs of items whose bounds do not overlap any seated item batch into a single
`Marks` layer, so a layer break is spent only where content really overlaps.

### Slots

```rust
pub struct Slot {
    pub item: ItemRef, pub allocation: Rect, pub to_view: Affine2,
    pub clip: ClipShape, pub generation: BindingGeneration, pub depth: u8,
}
pub enum SlotAnswer {
    Commands { list: PaintList, measured: Option<Size2> },
    Texture { key: u64, content_generation: u64 },
    Pending,
    Refused(Refusal),                   // Denied | Withdrawn | TooDeep | Failed
}
```

`depth` counts enclosing slots. `SlotSettings::max_depth` defaults to 4, the
default the hosting relay plan already names. Past it `scenery` answers
`TooDeep` without asking the host. A refusal advances `generation`, removes the
content layer from the next frame, and paints the item's own mark in its place.

### Gestures

```rust
pub enum ViewRequest {
    Select { target: Target, mode: SelectMode }, Activate(ItemRef), Context(Target, Vec2),
    BeginMove(ItemRef), Move { item: ItemRef, to: Vec2 }, EndMove(ItemRef), CancelMove(ItemRef),
    Marquee { rect: Rect, mode: SelectMode, done: bool },
    Camera(Camera), Child { slot: SlotRef, event: ChildEvent },
}
pub enum Target { Item(ItemRef), Link(LinkRef), Fold(FoldRef), Region(RegionRef), Ground(Vec2) }
```

`GestureSettings` holds the button and modifier table, click slop (4 px), link
reach (6 px), fold badge reach (12 px), wheel step (1.15), glide decay (0.85),
touch rules and hit priority. Defaults are Map's present values. A host applies
a request or drops it; dropping `BeginMove` makes the rest of that press inert.

### Spatial renderer

```rust
pub trait SpatialRenderer {
    type Picture; type Error;
    fn abilities(&self) -> Abilities;
    fn set_ground(&mut self, ground: &dyn GroundSource);
    fn frame(&mut self, view: &SpatialView, cards: &[Card], lines: &[Line]) -> Result<Self::Picture, Self::Error>;
    fn project(&self, at: [f32; 3]) -> Option<ScreenPoint>;
    fn pick(&self, at: [f32; 2]) -> Option<SpatialHit>;
}
```

This is the trait the scene depth plan sketched
(`graphshell/design_docs/graphshell_docs/implementation_strategy/2026-12-16_scene_depth_plan.md`),
with the picture type left to the adapter so that `scenery` needs no wgpu.
`HeightField` implements it on the CPU for tests. A card's elevation comes from
the caller until `sceno` carries one.

### Motion

```rust
pub struct Shifter { /* physics, bodies, roles, sampler */ }
pub enum Keys { Assigned, Supplied(Box<dyn Fn(InstanceId) -> NodeIndex>) }
pub struct Sample { pub epoch: SceneEpoch, pub binding: u64, pub positions: Vec<(InstanceId, Vec2)> }
```

`bind(epoch, tables, forces, roles)` starts a binding; `patch` adds and retires
bodies; `sample()` implements `PositionSource`. `sceno::Hold` maps to Seiche's
role of the same name. Encoded axes are fixed on the body.

### Map's scene

Cartography gains a `MapScene`: `SceneTables`, an epoch, a revision, and two
maps, `instance → (NodeKey, member, lifetime)` and `NodeKey → instances`.
`Graph::changes_since` patches it on the path that already patches `LookTable`,
`Places` and `HeldLinks`. A graph replacement starts a new epoch. Instance ids
are not reused inside an epoch even though petgraph reuses node indices.

## Invariants

1. **One geometry.** The painted bounds, the pick and the accessibility bounds
   of each appearance in a frame come from the same `ItemGeometry`.
2. **Topmost painted is topmost picked.** Both sort by `StackKey`.
3. **A reference names one occurrence.** An `ItemRef` with another view, an
   earlier epoch or a retired instance resolves to nothing. It is never
   reassigned, whether or not the same source survives elsewhere.
4. **Input is judged against the frame on screen.** A pick carries the
   `FrameStamp` it was made against, and an older stamp fails.
5. **Refused means gone.** After a refusal no layer, semantic item or input
   route mentions that content.
6. **Motion is an overlay.** Samples never write to `SceneTables`, a score, a
   seed or a saved view. A move is saved only by a host's own command.
7. **Late results are rejected.** A sample or measurement from an earlier
   binding, epoch or generation is discarded.
8. **Lift is not elevation.** View lift moves the upright picture. Elevation
   belongs to the scene and the spatial renderer.
9. **Incremental equals fresh.** A patched view and a rebuilt one present the
   same frame.
10. **Spaces compose.** Every item goes through `space_to_world`. No consumer
    reads `transform.translate` as a world position.

## Edge cases

| Case | Behaviour |
| --- | --- |
| Item removed while pressed or dragged | Capture ends, `CancelMove` or `ChildEvent::Cancel` is sent once, later moves are inert |
| Item reordered between press and release | The press keeps its `ItemRef`, so the release goes to the same occurrence |
| Remote scene in a new epoch | Per D2, a source with one occurrence on each side carries selection and focus. Folded and hidden occurrences count. Drags and captures always end |
| Hit shape larger than the body | Clicks use the hit shape. Bounds and paint use the body |
| Non-invertible or non-finite transform | The item is neither painted nor picked, and is counted in the frame's report |
| Point item | Painted at the mark's size, with the setting's minimum hit reach |
| Screen-sized item at low zoom | Bounds are screen-sized for culling, labels and picks alike |
| Item in a fold | Its links attach to the stand-in. A click on the stand-in names the fold |
| Both ends of a link hidden | Not painted, not picked |
| Child wants a wheel event at its scroll end | The child answers unhandled and the parent zooms |
| Slot allocation changes | The child is asked again at its new size. Zoom alone never reflows it |
| Assigned cell with a larger child | Clipped to the cell |
| Seiche off, paused or refused | Solved positions and Scenotime transitions, with the same ids |
| Terrain covers a card | The pick returns the ground. A partly covered card picks only where it shows |

## Feature targets

Each target lists its done-conditions. Order is only what the dependencies
force: consumers need the view, and Map's motion needs `sceneshifter`.

### V1. The view core

`camera`, `fit`, `geometry`, `order`, `cull`, `choice`, `labels`, `links`,
`hit`, `carry` and `view` in `scenery`.

- Projection and its inverse agree within 0.01 px across yaw, tilt and zoom at
  the limits. Each fit preset reproduces the numbers of the function it
  replaces on that function's own test cases.
- A scene with two occurrences of one source gives them different marks,
  non-square sizes, holds and hit targets. After a reorder, and after deleting
  either one, the old reference resolves to the same occurrence or to nothing.
- For 1,000 seeded scenes, the item picked at a point is the last one painted
  there, checked against the painted shapes by an independent rasteriser.
- With `StackRule::Authored`, a flat camera and no view overrides, `pick`
  agrees with `SceneTables::pick` on the same scenes.
- A patched view equals a fresh one given the same view state after random
  edit sequences. Extend with [spatial stability F1](2026-12-24_spatial_stability_plan.md#f1-enlarge-a-selection)
  for hits on enlarged edges and culling near the viewport.
- `--no-default-features` builds without `scenomise` and `paint_list_api`, on
  native, `wasm32-unknown-unknown` and `wasm32-wasip2`.

### V2. Paint and slots

- Every standard mark, link form, region and label paints from a scene with no
  graph or document engine present, and the picture is captured.
- A document slot inside a scene and a scene inside a document both work,
  including a scene inside a document slot on another scene. Checked:
  assigned and measured reflow, page scroll against scene pan and zoom,
  clipping, capture loss, keyboard traversal and stale callbacks.
- A denied, withdrawn or too-deep slot paints none of its last content on the
  next frame and receives no event. The test first shows the same content and
  input arriving while allowed.
- Seated content and plain bodies that overlap paint in depth order.

### V3. Gestures and traversal

- One recorded input script gives the same requests on native and web hosts.
- Changing a binding, a distance or a touch rule in settings changes the
  requests. The defaults reproduce Map's present gestures.
- Arrow keys reach the nearest item in a direction, every item is reachable,
  and the order read by a screen reader names the same targets.
- Follow up with [spatial stability F2](2026-12-24_spatial_stability_plan.md#f2-compare-and-dismiss).
  Keyboard and pointer distinguish a reference from its original. Closing
  Focus discards only local state and returns keyboard focus safely.

### V4. Motion

- Turning Seiche on and off preserves instance ids, solved targets and
  authored coordinates. Pin, release, pause and restore each return the item to
  where the role says.
- A sample taken before a rebind or a removal is discarded.
- `PhysicsBoard`'s callers run on `sceneshifter` and the type is gone.
- Map's recorded layouts are unchanged with supplied keys. Check that
  leaving Living map restores current solved targets and no comparison
  creates a body.

### V5. Depth

- Flat, tilted and spatial picks agree with the visible geometry. In a tilted
  view a click on the visible part of a raised card selects it.
- On the height field, a hill hides a card, a click on the hidden part returns
  the ground, and the card answers again once the camera turns.
- View lift and elevation set together stay separate in the record.

### V6. Map

- `MapScene` is the only source of positions, order and bounds for paint,
  picking and accessibility. `NodeKey` does not appear in the frame, pick,
  label or camera paths.
- One page shown twice has two bodies, two click areas and two names.
- The large maps plan's limits hold on the M4, at 10,000 pages on both paint
  paths: rest, pan and zoom under 8 ms, select under 16 ms, a new title or page
  and its frame under 16 ms. The measurement is that plan's own
  `canvas::tests::scale::frame_cost_by_map_size`.
- Per D8, a new neighbour is placed by `place_neighbors`, an opened fold by
  `unfold_corridor`, and focus uses `FocusSession`. The spatial stability
  plan's conditions hold on a Map fixture, and the seed at +12, +12 is gone.
- Saved maps open unchanged.
- Intake with and without motion preserves existing positions and roles
  for unrelated additions. Check linked, mixed and repeated arrivals (D13,
  D15) and Turnstone's portable intake.
- Enter and leave focus beside Fit selection (D11). Recompile, move the
  homes, reorder the roots and remove the focused occurrence (D12).

For the [spatial stability follow-up](2026-12-24_spatial_stability_plan.md#feature-targets-and-done-conditions),
run F1 to F3 on the same graph in Atlas, Workbench and Living map, with
both detail settings. Check scoped overrides and fallbacks with F4.
A free-space insertion leaves existing positions intact. Peek and Enter
keep the parent fold. Only Expand here requests corridor placement. S1 to
S3 gate durable edits. S4 measures the edit through its next frame.

### V7. The other surfaces

| Surface | Done when |
| --- | --- |
| Remote boards | Clicks, keyboard, drag requests and accessibility bounds work. Items in a nested space land where the space puts them. Fold and item accessibility keys cannot collide |
| Mere-view | Uses `scenery` directly. The hidden Cartography canvas and `separate()` are gone. Check available and absent faces, including provider withdrawal, against D14 |
| Cambium swatches | `GraphViewport`, label layout and hit bounds come from `scenery`. Wheel zoom holds the point under the pointer. The eight repositories that call the swatch build and pass |
| Turnstone web product and practice views | Their own fits and `to_screen` are gone |
| Woodshed Stage | Overview, related and relationship views use `scenery`; board motion uses `sceneshifter` |
| isocosm world viewer, Mesocosm scene leaf | Their own fits are gone, and the leaf's items can be picked |
| Knot recipe scenes, Cleromancy ambient scene | Their own normalising and inverse are gone, and item scale and space are honoured |

### V8. Host parity

- The portable application and its native and web hosts keep saved views,
  edits, projection offers and input behaviour.
- Painted bounds, picks and accessibility bounds are compared at 0.75, 1, 1.5
  and 2 device scale on native and web, for Map, a remote board and a swatch.
- A target shifted by 3 px, and one from an earlier frame, each fail the
  comparison. Both are run beside the passing case.

## Findings

All from reading the code on 2026-12-25 at scenograph 2067c4f and graphshell
74f5ff31, except where a run is named. F3 to F6 were reproduced on 2026-12-26 (F20 and F21).

- **F1.** 152 of Cartography's 285 Rust files name `NodeKey`. Paint, picking
  and camera code mostly use it as an opaque id. The graph enters through the
  producers of looks, labels, faces, links, folds and routes.
- **F2.** Bounds become a camera in three places: `framing.rs`,
  `lifecycle.rs` and `board_scene.rs` under
  `graphshell/host/crates/canvas/cartography/src/canvas/`. `content_fit`
  ignores yaw and tilt. Four more fits sit in Woodshed, isocosm, Mesocosm and
  Turnstone's web port. Zoom about a point is written six times and
  normalising a scene to 0..1 six times.
- **F3.** Map picks by depth (`input/pointer.rs`, `pick_at`) but paints fixed
  layers: tiers, stems, bodies, node content, faces, pins
  (`frame/render_loop.rs`). A farther face can cover a nearer body that still
  takes the click.
- **F4.** Map's accessibility rectangle (`reader.rs`, `item_rect`) uses the
  ground position and ignores lift. Picking uses the lifted billboard.
- **F5.** The remote board takes no input. `board_scene`
  (`graphshell/host/crates/graphshell/graphshell-host/src/board.rs`) reads
  `transform.translate` and ignores `item.space`.
- **F6.** Remote board accessibility parses the card id as a number and falls
  back to the row number for `fold:N`, which can equal an instance id
  (`turnstone/ports/graphshell/src/web_tree/remote.rs`, `board_semantics`).
- **F7.** `set_projection_score` and `set_compiled_projection` keep only the
  first occurrence of a node, so Map cannot show one page twice today.
- **F8.** Remote snapshots carry a source and an instance id and no occurrence
  id. Only `CompiledProjection` has occurrences.
- **F9.** On the M4 at 10,000 pages, the default path has taken 5.9 ms at rest,
  8.0 panning, 7.9 zooming and 10.0 selecting (large maps receipts, 2026-12-23),
  and 3.1, 3.3, 4.6 and 4.0 (2026-12-26, graphshell `ab1e70056`). Other work
  shared the machine both times, and Cartography changed in between, so the gap
  is unexplained. This finding first said that panning had no slack, which
  rested on the first run alone. One run can be off by about double, so V6
  compares runs taken back to back.
- **F10.** Seiche keys bodies by `petgraph::stable_graph::NodeIndex`
  (`seiche-model/src/lib.rs`) and has no graph-kernel dependency.
- **F11.** Run: the family cycle check on manifest copies of ten repositories
  passes with both new edges added, and fails with a deliberate
  `scenery` to `cambium` edge.
- **F12.** Map has none of the spatial stability behaviour.
  `mint_node_as_with_transition` (`input.rs`) seeds at +12, +12 and settles;
  `expand_fold` removes the fold and makes no room.
- **F13.** `sceno::Representation::LivePane` cannot say what fills it. The
  hosting relay plan's P5 and P6 own that and await their own rulings.
- **F14.** Two checkouts hold unlanded work near these files:
  `cambium-dial` and `turnstone-dial` in Rootstock and Sprigging, and
  `graphshell-synthesis` and `turnstone-synthesis` in canvas and swatch files.
- **F15.** A Cambium swatch stretches each axis of its 0..1 positions to the
  leaf separately (`GraphViewport::project`, Sprigging `glyphs.rs`), and has no
  fit. A `scenery` camera has one zoom, so the swatch scales positions into
  leaf pixels when it builds its scene, again when the leaf resizes, and turns
  its fractional pan into pixels. The picture stays as it is.
- **F16. The platform's `hypot` differs between hosts.** The recorded input
  script gave other numbers as WebAssembly than on Windows. `f32::hypot` comes
  from each platform's own library. `scenery` now takes a square root in f64,
  which is exact everywhere, and the script agrees to the last bit.
- **F17. A settle budget survives a change of law.** `Physics::settle` keeps the
  larger of the old and new remaining ticks, so a law that rests, set after one
  that never does, ran without end. A `Shifter` test showed it. `Shifter` now
  halts before it settles. `PhysicsBoard` has the fault, now run: after Orbit,
  Kinds, Flock or Sync it never rests under Springs, and a `Shifter` does.
- **F18. A scene records only pinned holds.** `SceneTables` refuses an honoured
  hold of any kind but `Hold::Pinned`. A host that wants seeded or anchored
  bodies says so through `BodySource::hold` or `Roles`.

- **F19 (2026-12-26).** Cartography's `tests/arrangement_goldens.rs`
  hashes strategy projections before motion and has no folds. It cannot
  decide D9. Check the supplied keys as well as the projection hashes.
- **F20 (2026-12-26).** Reproduced F6 in the remote reader's key expression.
  A summary's row number can be an ordinary item's id even in a two-card view.

- **F21 (2026-12-26).** Reproduced F3 to F5 before changing the paths.
  A face was painted ten commands after the nearer body that took the click.
  The reader missed the lifted centre by 120 px. A card under a translated
  parent missed by the parent's full (100, 50) offset.
- **F22 (2026-12-26).** The swatch's default wheel handler discarded the
  pointer. Woodshed limits zoom to 0.25 through 8, Cleromancy to 0.1 through
  8 in thousandths and Knot to 0.25 through 4. Anchoring the requested
  factor before applying the host's limit would still move the target (D10).

- **F23 (2026-12-26).** Map's `set_max_dom_gnodes(0)` sets one seat, so
  F3 reproduced a seated face over a direct body, not two direct cards.
  Treating all faces as a final pass over a single document does not
  preserve depth. A body between overlapping seats still needs D5.
- **F24 (2026-12-26).** Graphshell's `LiveEndpoint::append_titled`
  interns `card:0` on every append. Two cards from it cannot carry focus
  into a new epoch under D2. The unique-source control must explicitly
  give the second card another source.
- **F25 (2026-12-26).** Converting a fixed card to world units and back
  changed a 120 px width to 120.00001. Screen sizing takes the accepted
  card dimensions directly.

- **F26 (2026-12-26).** A concurrent commit hook temporarily removed
  unstaged tracked edits during three Graphshell board runs. All reported
  15 passes, omitting the five new board tests. Count a caller
  run only when its specific test names are present.

- **F27 (2026-12-26).** Turnstone builds `ports/graphshell/src/web.rs` in
  the separate `ports/graphshell/web` workspace. Checking the port library
  with its `web` feature misses practice, the product projection and remote
  input. The two manifests have distinct dependency lists.
- **F28 (2026-12-26).** A second sample between a pointer move and its
  release can invalidate the stamp of the picture still on screen. Card
  input must read the displayed frame; the next presentation or a replaced
  binding retires it. A wrong viewport must not itself replace that frame.
- **F29 (2026-12-26).** The eight swatch repositories in the engine
  inventory are Cambium, Cleromancy, Graphshell, Isocosm, Knot-editor,
  Retinue, Turnstone and Woodshed. Include the `graph_canvas_swatch`
  variants when looking for them. Signalman's network view matches
  `Zoom` directly and accepts 0.5 through 3.
- **F30 (2026-12-27).** Woodshed's Overview and Relationship paths took
  item translations as world positions. The local origin is not the
  centre of a scaled footprint, and a parent space can move both. The
  shared projection now resolves the parent before normalising the
  centre. This fixes where an existing layout appears; it does not choose
  the layout or decide which relationships to show.
- **F31 (2026-12-27).** Signalman's peer mark started at y=910 in a
  900 px window. A painted rectangle alone does not say a user can
  press it. With the mark visible the press did capture it, but an
  outside release delivered a drag end without a click. The network
  view now selects the held peer on a completed drag, not on cancel.

- **F32 (2026-12-27).** A moving player did not change the minimap
  geometry. Retain the presented view across marker, tint and hold changes;
  replacing the scene retires the pick. The world viewer can borrow the
  remote scene instead of cloning every card and relation at paint.
- **F33 (2026-12-27).** Mere-view already solved the catalog before its
  front built a second graph or cloned a session graph. A second camera
  projection and an extra coloured square on every node were avoidable.
  The front can use the solved catalog, one scene and the swatch's
  inverse. Reading the picture must not advance the targets.
- **F34 (2026-12-27).** The scale test timed edits only after running both
  paths, on whichever path ran last. Adding its separate median edit and
  median frame would also mix different interactions. Time each pair,
  with a fresh graph for each path.

- **F35 (2026-12-27).** A fit can change the requested camera before
  the next paint. An input test simulated a click on that future image,
  then a drag started a pan. Present the fitted frame before the click.
  A pending camera change does not retarget the displayed picture.
- **F36 (2026-12-27).** Graph membership and the reader used to keep
  separate lifetime registries. A single sparse Map slot can own its
  action key. A compiled source with two occurrences cannot use a
  page-keyed seat for both. A bare score ordinal is not a durable key.

- **F37 (2026-12-27).** Both ingest and navigation seeded new pages at
  +12,+12. They now use the same edit operation. A folded summary borrows
  a member's Seiche key but not its position. Project the riders out from
  that body's centre before publishing positions.
- **F38 (2026-12-27).** The solver exempts directly linked pairs from
  residual separation. In a square-card grid with seven additions, two
  adjacent linked pairs still touch. The non-linked clearance condition
  passed. D15 retains that distinction.
- **F39 (2026-12-27).** A cross-repository duplicate check found Map's
  nearest-candidate selector identical to `scenery::cull::keep_first`.
  Both seats and labels can call the same code.

- **F40 (2026-12-27).** The pooled document painted its seats in CSS
  stacking order. Equal depths could leave allocation order to decide
  the front item, while direct faces sat on a separate layer. Give each
  visible seat its displayed rank and interleave the transformed subtrees
  with the direct paint runs. The GPU accepts that same order.
- **F41 (2026-12-27).** Sending everything past the first seat to CPU
  paint lost disjoint bodies from the GPU texture. Testing the full box
  of a GPU body was too broad too: two 55.41 px bodies touched along a
  1.98 px strip, but the earlier icon was inset. Only earlier content
  drawn above the texture can require a later body to leave it.
- **F42 (2026-12-27).** A paused Map restores its held coordinates on
  the next frame. Writing only to the intermediate view left all three
  test cards at the origin. Supply the coordinates to the paused
  controller and test the frame after a card moves clear as well.

- **F43 (2026-12-27).** Cartography's page-keyed `SlotAssigner` and
  `gnode_of` repeat the shared seat allocator and its reverse lookup.
  The page key forced repeated and rectangular items out of the pool.
  A graph page can own multiple live seats, one per occurrence.
- **F44 (2026-12-27).** Map focus entry was called from the controller
  tests only. Fit selection already has a separate camera-only meaning.
  Turnstone's web toolbar and command dispatch need the focus action.

- **F45 (2026-12-27).** A move within click slop followed by a pan
  lost the initial pixels in Gestures. Map tests require the entire
  displacement from the press. Retain the press origin for the first
  pan step. Expose the active target, panning state and saved velocity
  rather than recognizing the same drag and glide again in the host.
- **F46 (2026-12-27).** The Mesocosm specimen diagram projects with
  SlabCamera, then fits uniformly within a 350 by 95 interior on a
  420 by 150 leaf. UnitFrame stretches each axis independently. Use
  Extent's uniform fit, then subtract the centre before scaling to keep
  the old fractional positions bit for bit.

- **F47 (2026-12-27).** A whole-map result from
  `canvas::tests::scale::frame_cost_by_map_size` does not imply a pass
  on the crowded portion of the same map. On M4 the GPU zoom cost
  exceeded 8 ms there both before and after the mounted input change.
  Keep those measurements separate. The adaptive Map work changes
  stacking and caching on the same path.

- **F48 (2026-12-27).** The plain GPU upload in
  `canvas/node_tier/frame.rs` calculated another solid from the page's
  look. The graph can still have both a position and a look after an
  occurrence retires. `canvas/map_scene/upload.rs` now requires the
  mounted binding and its prepared solid. The page row is the buffer
  address for links and Seiche, not the item's lifetime.

- **F49 (2026-12-27).** `MapScene`'s arrival adapter in
  `canvas/map_scene/stability.rs` uses the selection or the first existing
  page if it finds no attachment. This makes adding an unrelated address
  capable of relaxing an existing overlap. Turnstone's local intake test
  requires unchanged existing coordinates in this case. It is not a
  ruling on whether the ends of a link must clear one another. D13 keeps
  the fallback as a centre only. D15 retains the exemption in F38.

- **F50 (2026-12-27).** Mere-view's `view/front.rs` reads saved
  cartography positions, sizes, paused state and selection but builds
  glyphs. Cartography also reads saved faces and sprites. The Sprigging
  leaf receives paint commands; its `PaintCx` has no image-resource
  registration method. Saved geometry alone does not establish that an
  image or custom face was restored. D14 keeps the choice in the scene
  even if an asset is absent. Sprigging now carries image resources
  with the leaf and rekeys them as it joins a frame.

- **F51 (2026-12-28).** Capture loss and withdrawal differ. Losing
  capture while a slot is live sends one cancel. A refused slot receives
  nothing, even a cancel. Dropping a binding invalidates its late
  measurements. On a board, revoking permission to drag ends a permitted
  move as a release, while cancelling the pointer restores its start.
  See `scenery/src/gesture/press.rs` and Cartography's
  `canvas/tests/permitted_actions.rs`.

- **F52 (2026-12-28).** A board press in Turnstone web stops at
  `web_tree/gestures.rs` before Cambium can focus the graph. Chrome
  showed card 5 as selected and focused while the page body still had
  the keyboard. Focusing the canvas alone moved browser focus to the
  mirror but left the graph key handler inactive. Ask the existing
  graph focus handler to take focus as well, without selecting a Map
  member or sending a second press.

- **F53 (2026-12-28).** The original device test sent context clicks
  across the board to measure hit bounds. With a touch held down,
  this changed the gesture under test. Read the displayed frame under
  its stamp, resolve the expected reader key and scan with the same
  `item_at` as the gesture handler. Test actual presses separately.

- **F54 (2026-12-28).** [ViewInput](../../../crates/scenery/src/view.rs)
  has motion and lift inputs. [Target](../../../crates/scenery/src/refs.rs)
  identifies an item, link, fold, region or ground. The proposed selection
  scale and independent comparison identity remain to be added.

## Progress

- **2026-12-25.** Read the code and every consumer, settled D1 to D8 and wrote
  this design.
- **2026-12-25.** Aligned the planned V1, V3, V4 and V6 checks with
  spatial-stability D5 for selection scale, Gather and placement policies.
- **2026-12-25.** Built V1. Four choices were made while writing it.
  `SceneView::present` returns a stamp and the view answers for the frame, so
  bounds for a screen reader are read when asked for and cost Map nothing per
  frame. Links attach to an item's foot once it is raised, as Map's do. A
  routed link keeps its bends and follows its ends when motion carries them.
  `InstanceId` in `sceno` gained an order, like the other scene ids.
- **2026-12-25.** Built V2 and V3. A frame is a list of layers, and an item
  rises above hosted content only where it overlaps it, so a scene of separate
  live pages still paints in one layer beneath them. A slot's answer carries
  content of the host's own type, which `paint` fixes as another frame, a
  texture, or something the host draws itself. A link to a folded group now
  stops at the edge of its disc, where before its arrow was hidden under it;
  the setting that keeps Map's link pictures leaves that as Map has it. The
  gesture bindings were read from Map's code and are checked against Map's own
  tests in V6.
- **2026-12-25.** Built the V4 adapter. An item's role comes from its own
  setting, then the hold it was solved with, then its group, then the default.
  The members of a fold shown as a summary ride on the fold's one body, where
  Map today gives each member a body, so Map's recorded layouts decide whether
  that needs a setting. A held body is reported at the pointer at once. Assigned
  keys are never used twice.
- **2026-12-25.** Built V5. `HeightField` draws by filling faces and picks by
  following a line into the scene, so each checks the other. A card keeps its
  lift and its elevation in separate fields, and a caller chooses whether it
  stands on its lower edge or its middle.
- **2026-12-26.** Compared a `Shifter` with `PhysicsBoard` over every law, and
  they agree to the last bit. A `Shifter` knows no permissions, so a host asks
  before it grabs: `scene_motion` in Cartography turns a stage into forces and
  says what a viewer may do with an item. Measured Map on the M4 before any
  change, and corrected F9.
- **2026-12-26.** Settled D9, checked the quiet M4 baseline and reproduced
  the remote key collision.
- **2026-12-26.** Reproduced F3 to F5, recorded the old card positions for
  all twelve laws and settled D10. The swatch's two-axis projection uses
  leaf pixels, with the camera above it as in F15. Added `unit` in
  `scenery` and checked the shared crates and bare wasm builds. The
  application changes are not yet qualified.
- **2026-12-26.** In the shared checkout the new card adapter binds the
  mounted tables or projects local card lists. Replaced Cartography's rest
  tracker and recorded the old Windows laws as tests. The twelve digests
  and thirty supplied-key strategy hashes match. F3's seated/direct case
  and F4 pass; the general D5 and D1 changes remain open. The F5 and F6
  controls exercise the host library, not the Turnstone browser.
- **2026-12-26.** The revised host suite passed 20 board tests and
  the GPU test exercised the card Shifter. Local consumer edits cover
  Turnstone's practice and product fits, the Woodshed overview, swatch
  projection and wheel anchors, world viewer, scene leaf, recipe and
  ambient scenes. Those edits are unqualified. The breaking caller swap
  stays local pending consumer builds. The independent F4 reader fix
  landed in graphshell `ce224b0b7`. Mere-view still has its hidden
  canvas. V8 requires actual device-scale runs on both hosts.
- **2026-12-26.** Wired Turnstone's remote producer and capture listener
  to the displayed board, including keyboard traversal, pointer capture
  loss and a camera relative to the board fit. The web package compiled in
  the paired checkout. Practice sizing and cancel handling changed again
  after that check. Neither a compiler check nor the board library tests
  exercise the browser event loop. Checked the swatch inventory (F29).
- **2026-12-26.** Exercised Woodshed's Stage against the paired local
  Graphshell and Cambium checkouts. The paused, reduced-motion, pinned and
  anchor cases pass along with the camera, wheel and parent-space tests.
  Made the shared unit frame comparable so a retained host can save the
  exact drag inverse rather than two rounded endpoints.
- **2026-12-27.** The displayed board tests include release between paints
  and keeping the wheel anchor. Turnstone's web application compiled again
  after the practice changes, and the native reader passed with matching
  local dependencies. Checked the default and raw swatch paths in Cambium,
  the recipe wheel against its limits in Knot and rounded zoom in
  Cleromancy. These checks do not exercise native or browser pixels.
- **2026-12-27.** Landed the host adapter and displayed frame changes
  in Graphshell `bed9b4b96`, initially retaining the old name for the
  application transition. Reproduced F31 and checked all eight Signalman
  network tests with the paired Cambium checkout.
- **2026-12-27.** Published Cambium `cf1a8085` and the four matching
  hosts: Cleromancy `d4cac9b`, Knot-editor `a2a1ab2`, Woodshed `770799de`
  and Retinue `97428b8186e`. The default wheel carries its anchor. The
  raw path and named zoom controls remain distinct. The matching callers
  are four of the eight repositories in F29, not the whole V7 gate.
- **2026-12-27.** Turnstone `79185711` uses the new reader, practice,
  product and remote paths. Repeated the native reader tests and the web
  application build on branch dependencies. Repeated Stage with the
  published libraries. After both caller branches were free of
  `PhysicsBoard`, removed the alias in Graphshell `1a0971d99`. The board,
  camera, permissions, laws and supplied-key tests passed without it.
  D9's one-body Map fold is separate from the completed card move.
- **2026-12-27.** Isocosm `bd71c0b0` uses BoardScene fitting and shares
  minimap geometry between painting and picking. Scenograph `f86e7aa`
  moved measured disc clearance to the fractional leaf, retaining the
  evaluation order of Mere-view's five recorded layouts.
- **2026-12-27.** Graphshell `8c0d1d0c4` removed the hidden Canvas from
  Mere-view. Standard paint and the interaction targets use the same
  presented items. Map's projection, inverse and fits use scenery. A
  paired M4 run measured just the camera change, before MapScene and
  the remaining D5, D8 and D9 work.
- **2026-12-27.** Graphshell `7b1905988` presents Map bodies from a mounted
  SceneView. Repeated compiled rows keep their own marks, dimensions,
  positions, names and actions. Their clicks use the displayed frame.
  Rebinding matches by source and occurrence, retiring withdrawn copies.
  This is not the complete stack or stability gate.
- **2026-12-27.** Graphshell `0307afc32` uses `place_neighbors` in both
  entry paths, `unfold_corridor` on explicit expansion, one controller
  and one moving summary, and transient occurrence focus with return
  motion. Map tests cover 1 to 8 new pages at 100 and 1,000, opening a
  summary during focus, a collision on return and preserving a far home.
  See F38 for linked cards. These are controller and presentation checks.
- **2026-12-27.** Graphshell `d4b79dcae` uses displayed ranks for seated
  and unseated cards, a single pin stream and the same order for GPU
  draws. Tested all four seat counts on three overlapping items. Both
  10,000-page paths met the whole-map limits on M4. See F47 for crowded
  zoom. This doesn't certify live
  nested content or either headed host.
- **2026-12-27.** Recorded D11 and D12. Verified the engine libraries
  on Windows and Wasm, including optional depth. Added the uniform
  fractional fit and the gesture state needed for Map's saved views.
- **2026-12-27.** Integrated mounted input and focus with the adaptive
  Map changes. Both standard and adaptive detail passed the 10,000-page
  frame gate including the crowded region in F47.
- **2026-12-27.** Graphshell `4d4136958` and `e7f4b50e0` landed the
  combined changes and the GPU upload boundary. M4 passed both detail
  modes again after the upload change.
- **2026-12-27.** Isocosm `43dee302` uses the shared centred fit for
  founding diagrams. The dimetric projection stays in Isometer. Tested
  the Turnstone focus controls in Chrome and compared Map, remote board
  and swatch targets across four scales in each host. The portable
  intake check in F49 remains open.
- **2026-12-27.** Turnstone `d6d6afd1` combines the focus controls
  with per-view Map detail. The 24 device comparisons passed again on
  the merge. Verified F49 separately on its parent `9a6dcec7`. See the
  receipts for the eight repositories, including the distinction
  between the display tests and the wider application suites.
- **2026-12-28.** Recorded Mark's D13 to D15. Cartography groups linked
  arrivals before fallback placements, omitting later arrivals from
  the active solve. Only the fallback solve fixes existing bodies in
  its temporary layout. Both M4 detail modes passed on both paint paths.
  Mere-view now resolves saved faces through Cartography. A changed
  provider refreshes paint without restarting the current gesture.
  Cambium `ae30be71` carries pixels through the native and portable
  frames and retained fragments. The nested device test covers F51.
- **2026-12-28.** Turnstone retained the original intake assertion
  and took up D13. Web board presses request browser and graph focus.
  The host comparisons now cover saved edits, camera restoration,
  offers, keyboard and touch. Bounds probes leave gestures untouched.
- **2026-12-28.** Reconciled the spatial stability checks with the built
  view and D9 to D12. Added D6 of spatial stability to the follow-up,
  including per-view detail choices, reference identity and host styling.
