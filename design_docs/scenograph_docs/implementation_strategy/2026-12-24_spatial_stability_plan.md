# Spatial stability and reversible focus

**Status: in progress, 2026-12-30.** Map has neighbourhood Focus, a
separate Fit selection command and per-view detail controls. D5 and D6
describe the next steps. Temporary comparisons, composable effects and
the customization examples below are proposed.

Inspect **Tides**. Its dot grows into a card showing the next high tide.
Nearby stations keep their labels. Farther away, the coast and a few port
names still tell you where you are. Open **Harbour** and Tides leaves a
faint outline for a few seconds. The map stays put.

You could keep the outline and turn off the growth, or read the same card
beside the map. The first useful step is still just making a selection
larger in place.

[Compose Focus](#composable-focus) ·
[Customize the interface](#customizing-the-interface) ·
[Enlarge and Gather](#focus-as-a-temporary-projection) ·
[Placement policies](#placement-policies) ·
[Implementation and tests](#feature-targets-and-done-conditions) ·
[Findings](#findings)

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

- **D5. Temporary Focus and placement policies (Mark, 2026-12-25).** Refines
  D2 and D4 and amends D3 for drags inside Focus.
  “let's go with that.” “i'm especially interested in focus as a temporary projection and the different placement policies. heck, even something as simple as enlarging selected nodes relative to nodes not in focus would be interesting!”

  The accepted direction is to look for open space first, gather temporary
  appearances in Focus, let each view choose a placement policy and reserve
  constrained movement for cases that need it. Dragging a gathered appearance
  rearranges the comparison. A deliberate **Move here** still has D3's
  unpinned placement semantics on the map. D4's explicit expansion remains
  available alongside Peek and Enter. Names, scale values and defaults below
  are design proposals to test.

  Links: area The stack · draws on spatial-stability D2, spatial-stability D4, shared-view D8 · amends spatial-stability D3 · summary Enlarge selected items or gather temporary appearances in Focus and choose placement per view with free space tried first

- **D6. Composable Focus (Mark, 2026-12-28).** Refines D5.
  “i like the idea of composable focus.” “i'm especially interested in peripheral vision, semantic magnification, and afterglow.”
  “indeed, i like the idea of composable interfaces, generally... if people can customize turnstone or any of these apps to their liking through css (or other layout etc.) theming/styling, i think that would be incredible”

  Let people combine independent Focus effects in one view. Start with
  those three. Explore the same freedom for interfaces across apps.
  The controls, file syntax, thresholds and division of host work below
  are proposals to try. This decision adds no dependency or wire format.

  Links: area The stack · draws on spatial-stability D5, shared-view D11, shared-view D12 · summary Compose peripheral vision, semantic magnification and afterglow per view and explore user styling and layout across applications

## Composable Focus

A person should be able to say “keep my bearings, let me read this one
thing, and show me where I just was” without choosing between three modes.
Try four independent choices in a Focus preset.

| Choice | Examples | In the Tides example |
| --- | --- | --- |
| What to follow | Selection, permitted neighbours, a route, query results or recent inspections | Current page and one link out |
| Where to show it | In place, gathered, beside the map or in a child view | In place |
| What to show | Scale, labels, landmarks, excerpts, live content, a trace | A reading on the card, station labels and distant landmarks |
| How long | While held, while selected, until dismissed or for a short decay after inspection | Follow selection and briefly mark the last few stops |

Save the choices for reuse. Starting a preset in another pane evaluates
it against that pane's current permissions, data, camera and detail mode.
It carries no page IDs, sample text, timestamps or captured pictures.
A longer-lived list of particular pages would be a separate host object.

**Keep the existing controls.** Per [shared view D11 and D12](2026-12-25_shared_view_plan.md#decisions),
**Focus neighbors** starts the pane's neighbourhood preset. **Leave focus**
discards its appearances, timers and captures. Keep Fit selection and the
shortcuts unchanged. An independent selection style can still enlarge
what remains selected. Recompile against the latest homes using surviving
qualified roots. End the session if none survive. Neither command changes
the saved Map detail mode, camera fit or placement policy.

### Peripheral vision

Give context a job. Keep the selected page readable, leave direct
neighbours at their ordinary size and simplify the rest to glyphs and
a few names. Count links in the permitted visible graph, folding a
collapsed group into its stand-in. A distant linked station is a neighbour
even if an unrelated dot is closer on screen. Use screen space to decide
which labels fit. A host without links can offer a screen-radius rule and
identify it as such.

Reserve a few labels for familiar landmarks across the viewport.
Prefer user landmarks, then named summaries, then stable representatives
of occupied regions. Keep those labels while they still fit. Protect the
keyboard target, selection cues, pin indicators and meaningful data
encodings. Leave simplified items discoverable by pointer, keyboard and
assistive technology. With no root, return to ordinary detail. Try this
effect alone at 1× before changing size or colour.

### Semantic magnification

Spend extra space on information. A tide station can show a dot, its
name, the next high tide, then an interactive chart on explicit activation.
A reading map could show a title followed by the passage matching a query.
A short excerpt is content inside a card. It need not add a new scene type.

Use the pane's ordinary representation as the baseline. Choose detail from
the host's available representations, focus role and projected **pre-effect**
bounds. Apply scale once. Fit content within that allocation, keeping a
margin between promotion and demotion thresholds so the choice is stable.
Never feed the larger card back into the next size test or remeasure the
map. A preset can request more detail at 1× or keep detail fixed at 1.35×.

Request only visible, permitted content. Selecting a page never starts a
live document or transfers keyboard input. On activation, ask the host
for a live seat. If busy, show a permitted snapshot or card. On refusal
or revocation, immediately drop the withdrawn text, pixels, accessible
description and input route. Fall back to a permitted title or mark.
Ignore a late reply for a former appearance.

### Afterglow

When the user moves on from an explicitly inspected page, leave a small
trace at its current position. Try the last three stops for eight seconds
each. A return to a stop removes its old trace. Leaving it again starts
a fresh interval. Hover, background refresh, preview and programmatic
selection create no visits. Pointer and keyboard inspection count equally.

Store a bounded queue of qualified occurrences and monotonic times in
this view. A trace adds only a stroke or small tick. It never enlarges a
target, keeps a live seat, affects picking or changes the reading order.
Offer a steady tick until expiry for reduced motion. Let people clear
the traces or turn them off.
Stop scheduling frames when nothing is fading. On resume, expire by elapsed
time. Remove entries on withdrawal, removal, epoch change or dismissal.
Keep this separate from retained attention, pinning and any saved history.

### Combining effects

Resolve the permitted set once. For a property requested twice, try
active root before neighbour before recent before background. Resolve
each property separately. A recent neighbour can keep its ordinary label
and a fading tick. A selected neighbour grows only once. A keyboard ring
always stays visible. A reference and its original can show different
detail without competing for the same live input. Respect permission,
accessibility and resource limits throughout.

In Inspect, explain each result in the person's terms. For example,
“Title shown because this station is one link from Tides. Excerpt hidden
because the card is too narrow.” Use the winning rule and any later
limit to explain that result. Omit details the person cannot access.

Try these combinations with the same controls before adding more modes.

| Intent | Composition |
| --- | --- |
| Compare two pages | Two roots, shared neighbours between them, unique neighbours at the sides. Show the matching passage on each card |
| Find something new | Gather unread neighbours with excerpts until dismissed. Require an explicit host reading for unread status. An expired trace proves nothing |
| Keep a finger in the book | Hold one reference beside the map while following a route. Mark recent stops in place. Release the reference without a pin edit |
| Look past a hub | Exclude one hub from a temporary route query and highlight which paths remain. Leave the graph and its ordinary links intact |

## Focus as a temporary projection

Imagine a page about tides linked to a chart on the other side of a map.
Select **Tides** to read its label at a larger size. Choose **Gather** to
bring a reference to **Chart** alongside it. Drag the reference next to a
second note, make a link, then press Escape. The link survives. Chart's
map position has never changed. A second pane can still be looking at it.

### Enlarge in place

Use [`AttentionBook::selected`](../../../crates/scenograph/src/attention.rs)
or the focused occurrence set. `Attention::Forward` also includes foreground
pins. A foreground pin, a placement hold and a selection are distinct.
Select by occurrence so another appearance of the same page keeps its size.

- Offer **Normal** (1×) and adjustable **Enlarge**. Start trials at 1.35×
  on selected items and 1× elsewhere. Apply the factor once to the projected
  body about its screen centre. Multiple selections use the same rule.
  A change in selection invalidates the old and new bounds and affected
  labels and links. It never asks the solver to move other items.
- Derive the body, content transform, hit outline, attachments, clipping,
  culling and accessibility bounds from one final geometry record. Retain
  the content allocation and the map footprint. Transform input back into
  the original slot. An enlarged edge can enter the viewport even when the
  unscaled body is offscreen. Keep the shared paint and pick order.
- Limit growth at the pane edge, inside an assigned cell or where it would
  cover another selected target. Keep centres fixed. If space runs out, use
  an outline or label and offer Gather. Where size encodes a value, preserve
  the mark's size and enlarge its label or callout instead. Never inflate
  the value. Retain a visible selection cue at 1× and with motion disabled.

### Gather for comparison

`scenery` builds a small projection for one view over the current scene.
The selected roots stay at their own locations. Draw a temporary appearance
of each chosen neighbour near the roots. Show enough of the map to make
the origin clear. The originals remain in the map, including pinned ones.
There is no need to part ambient items or restore old homes on exit.

1. Ask the host for permitted direct links and affinity candidates. Resolve
   folded members to their stand-in, including summary folds. Deduplicate by
   occurrence or fold, never by source alone. Keep direct links first,
   then affinity and a stable key. Bound the visible set with the existing
   Focus settings and expose the remaining count with keyboard access.
2. Prefer the bearing from the roots to each original in the current view.
   Pack by actual screen bounds. Keep manually placed comparison cards
   still as candidates arrive. If the ring will not fit, use an ordered strip
   or list. Give each reference a distinct cue and a visible route home.
3. Keep a view-local identity for each reference, qualified by the session
   and generation, pointing to its originating `ItemRef` or fold. Use this
   identity for drawing, capture and accessibility. Resolve the origin
   again for commands. A reference consumes no durable instance slot,
   duplicate live input lease, simulation body or saved occurrence key.
4. On dismissal, discard the projection, cancel its input and return keyboard
   focus to the surviving root or next valid target. Optional return motion
   uses the current destination. Reduced motion settles immediately. Removal
   or a new epoch ends stale captures. Rebuild from surviving qualified keys
   locally or apply shared-view D2 for unambiguous remote selection.

### What an action changes

| Action | Immediate result | What survives dismissal |
| --- | --- | --- |
| Drag a gathered card | Reorder or reposition it inside the comparison | Nothing |
| Show on map | Reveal the original, navigating through its containing fold if needed | Camera or navigation change only |
| Link | Host validates the two origins and edits the graph | The link. Neither endpoint receives a new coordinate |
| Move here | Preview a destination on the map, showing origin and affected neighbours | One approved move on permitted axes. A held item needs an explicit pin edit |
| Keep another appearance here | Ask the host to create a distinct occurrence of the same source at a chosen map point | A new occurrence, only where the projection can author one. The original stays put |
| Pin | Name the original occurrence or all appearances and show the target | The explicit pin at the confirmed map coordinate |
| Escape or close | Discard uncommitted comparison state | Previously accepted commands remain independently undoable |

The host distinguishes a drag on an original from a drag on a comparison
card at pointer-down. Never infer intent from distance. Where a comparison
covers the destination, let the user choose a point on the underlying map
before applying. A refused operation leaves the comparison usable. Keep
keyboard equivalents for every command and a single traversal order within
the comparison. Announce each reference as a comparison item with its origin.

### Three ways into a fold

**Peek** shows member references in Focus. **Enter** navigates a child view
with its own camera and arrangement. Back restores the parent view. Use a
local projection for a flat fold that has no authored child space. Neither
action removes the fold or changes the parent layout. **Expand here** is
the explicit host edit that allocates space, reveals members and records
undo. Only Expand here can displace bystanders. If it fails, keep the
fold intact and leave Peek and Enter available.

## Customizing the interface

Try this first in Turnstone. In **Inspect**, point at a station and see
why it has a label, which theme supplied its outline and what kept the
chart from appearing. Open **Customize**. Thicken that line, dock the
reading beside the map and move the Focus controls into a compact strip.
Keep the strip for all maps but use the dock only in this pane. Preview
both changes without opening a page. Clear the line override later and
it follows the current theme again.

### One editor, three kinds of change

| What a person changes | Authoring surface | What the host applies |
| --- | --- | --- |
| Colour, font, spacing, radius, outline | Tabard theme, named controls or scoped CSS custom properties | Validated values for published roles. The host maps the same resolved values to CSS controls and canvas paint |
| Size and arrangement of the interface | Move, resize or reorder named parts in a layout editor, with an equivalent keyboard list | A layout of supported slots, including a reading pane, toolbar or comparison strip. The host measures, clips and routes input |
| What Focus follows, reveals and remembers | Independent controls or an editable preset | Typed options and requests to a host that advertises those capabilities |

Use the same named settings for the controls and their text view. Avoid a
second copy of a theme inside a preset. Give people stable names for
parts and states such as **selected**, **neighbour** and **recent**.
Scenery receives resolved values. It need not parse CSS, model a DOM for
each item or know which application supplied them.

**Illustrative CSS.** The input font property already appears in Turnstone
chrome. The pane selector and two map tokens are proposed. The host would
have to publish and resolve them before a canvas could use them.

```css
:root {
  --turnstone-omni-input-font-size: 17px;
}
.reading-map {
  --map-selection-outline-width: 3px;
  --map-recent-outline-color: var(--tabard-color-accent);
}
```

**Illustrative preset in TOML.** These are example controls for the host
editor, with no new scene serialization or parser implied.

```toml
[focus.reading]
follow = "selection"
neighbour_hops = 1
placement = "in-place"
selection_scale = 1.35
periphery = "landmarks"
detail = "excerpt-if-available"
afterglow_seconds = 8
afterglow_limit = 3
```

Set scale to 1 and leave detail on to read more without growing the mark.
Change placement to a side pane to keep dense or quantitative maps clear.
Set the duration to zero to turn off just the trace.
An app with no excerpts can still honour the outline and explain the
missing detail option. A stylesheet cannot choose a source, execute a
command, request live content, grant access or write a map coordinate.

### Scope, preview and recovery

1. Start from Tabard and app defaults. Resolve explicit personal overrides
   from family to app to named surface to this pane, most specific last.
   Show the inherited value, active override, affected instances and any
   host limit. Preserve unrelated settings when one value is reset.
2. Follow Graphshell's Inspect and Customize flow. Preview the current
   draft, Cancel without effects or Apply one undoable change in the chosen
   scope. Apply layout and hit geometry together. Store personal edits
   separately from shared definitions. Fork or promote explicitly.
3. Accept only advertised parts and valid values for this surface. Reject
   invalid edits with a reason and keep the working version. Show unsupported
   roles on import, keep them for round trips and never silently redirect
   them. Keep host navigation, permission prompts and a keyboard route to
   reset available even under a broken theme. A guest page cannot style
   the host, and shell overrides stay outside the page.
4. Try the same appearance in Turnstone Map and Tabard Workshop's graph
   swatch. Share the roles both support. Leave application-specific layout
   and reading commands with their owner. Test a second app against these
   shared roles before standardizing them.

The interface work belongs with the existing owners. See
`cambium/design_docs/cambium_docs/technical_architecture/control-tokens.md`
for controls, `graphshell/design_docs/graphshell_docs/implementation_strategy/2026-10-28_appearance_plan.md`
for Tabard adoption and
`graphshell/design_docs/graphshell_docs/implementation_strategy/2026-12-14_command_surfaces_plan.md`
(D12, D18 and D19) for editing, ownership and allowed slots. Scenograph's
part is the per-view result, its explanation and the tests below.

## Placement policies

A policy answers **what may move in this view when the graph changes?**
Focus answers **what would I like to see together right now?** Compose
effects with any policy. The same graph can be open in all three views
simultaneously.

| Proposed policy | When a neighbour arrives | Dragging an original | What happens on leaving the policy |
| --- | --- | --- | --- |
| **Atlas** | Search nearby free space with every existing item fixed. Preview any necessary local displacement | A permitted drop edits this map and can be undone | The map keeps accepted placements |
| **Workbench** | Put the new reference near the working selection. Make room in this pane's arrangement | Arrange the pane's working set. Explicitly apply chosen placements to the map | Keep the working set for this pane's lifetime. Discard or explicitly apply it before closing |
| **Living map** | Seed in open space, then let the configured forces act on eligible bodies | Steer a transient body. An explicit move or pin changes its target | Stop sampling and show the latest solved targets. Saving a proposed layout requires an explicit host command |

For example, an atlas can keep a reference library in familiar locations.
A workbench can group a few of those pages by topic for a writing session.
A living map can show how a new connection changes clusters. Changing the
graph can affect all three. Moving a comparison card affects one Focus
session inside one pane.

**Switching rules.** Try Atlas for new free maps. Open existing maps using
their saved arrangement, holds and motion settings without changing saved
data. A policy switch alone must never apply working coordinates, reset
seeds or write a score. Retain Workbench positions by qualified key while
the pane lives. On return, reconcile edits and retire missing keys. Never
offer a stale placement for automatic application. Each view owns its policy
and camera. A read-only view can still inspect, enlarge and gather.

**Limits.** Encoded axes, assigned cells, pins and host permissions govern
every map edit. Temporary cards can be compared freely even if their
originals are fixed. At a locked timeline position, preview the original x
and permit only y. A fully encoded item can still be inspected. Disable
unsupported edits with a reason. When Seiche is unavailable, show solved
positions and signal that motion is unavailable. Keep placement usable.

### Placement before relaxation

1. **Protect existing placements.** Establish eligibility, resolve holds,
   separate coordinate spaces and compute the permitted axes before the
   first write. Check the whole arriving group in stable occurrence order.
2. **Try empty space.** Query actual bounds near the anchor. Test nearby
   candidates and then wider candidates up to a configurable reach. Reserve
   each chosen position for the rest of the batch. Test padded footprints,
   pins, backdrops, folds and link clearance. Rank legal alternatives by
   proximity, route quality and stable tie-breaks. A successful batch updates
   new items, bounds and routes with zero old-item writes and zero relaxation
   steps. The [fixture experiment](../../archive_docs/receipts/2026-12-24_spatial_stability_plan_receipts.md#2026-12-25-fixed-placement-experiment)
   motivates this first attempt. It does not establish a production radius.
3. **Try constrained movement only where permitted.** Stage a bounded
   proposal from the unchanged baseline. Treat pinned and encoded coordinates
   as fixed. Anchored items finish home. Penalize displacement of existing
   seeded items under D2. Keep every exterior coordinate fixed through
   cleanup. Atlas previews affected neighbours before applying a change.
   Workbench can solve against its own temporary coordinates. Living map
   can sample motion after placement. In all three, correctness is checked
   with motion off.
4. **Report the result.** Distinguish a successful empty-space placement,
   a proposed displacement, exhaustion of the search and a fixed conflict.
   Never silently widen a region or stack new items at the origin. Keep a
   newly created graph item reachable if placement fails, for example in a
   list of unplaced pages. Offer a wider search, a scoped rearrangement or
   Enter for a fold. A full rearrangement remains an explicit command.

## Module boundaries and ownership

The [engine plan](2026-12-19_scenograph_engine_plan.md) sets crate boundaries.
The [shared view plan](2026-12-25_shared_view_plan.md) owns the common runtime
and Map migration. Graphshell supplies domain data, history and permissions.
Scenograph takes no dependency on Graphshell, Cambium or Inker.

| Authority | Responsibility |
| --- | --- |
| `sceno` and `scenotime` | Base scene, transforms, folds, holds, epochs and stable slots. Focus sends no scene diff. Preserve the wire formats |
| `scenograph` | Qualified occurrence keys, attention, explicit [seed checkpoints](../../../crates/scenograph/src/seed.rs) and settings. [Occurrence pins](2026-12-21_occurrence_pins_plan.md) owns persistence and reader compatibility |
| `scenery` | Resolve per-view effects, temporary appearances, traversal, comparison drags and policy state. Report why detail was limited. Emit explicit edit requests against a current frame |
| `scenomise` | Eligibility, local placement, conflict reports and validated proposals for base edits. Keep the existing full solve separate |
| `sceneshifter` | Optional motion samples bound to the live epoch and body generation. No writes from samples to authored or solved coordinates |
| Cartography and other hosts | Choose policies, supply permitted candidates and content, resolve user styles, authorize edits and publish a single undoable change. No app-specific duplicate geometry |

### Migrating the December 24 implementation

Retain [candidate selection](../../../crates/scenery/src/focus/helpers.rs),
`OccurrenceKey`, the existing [settings](../../../crates/scenograph/src/spatial.rs)
and [return motion](../../../crates/scenotime/src/return_motion.rs).
Change [`FocusSession`](../../../crates/scenery/src/focus.rs) to own only its
view references, offsets and pending requests. End the session without
restoring a saved scene. Remove implicit writes from `mark_linked` and
`exit`. Replace the test that commits a Focus drag with two tests, one for
moving the reference and one for an explicit base move onto an occupied
position. Retain collision resolution for the latter.

Keep `place_neighbors` and `unfold_corridor` as integration points. Split
candidate search from mutation and call `relax_incremental` only for an
eligible fallback. Retain the current sector fan and corridor as controls
while comparing the new choices. No second scene engine or saved Focus
format is required.

## Feature targets and done-conditions

Start with F1 and the S1 regressions. Try F3 in place before building
Gather. F2 adds comparisons using the same frame and gestures. F4 checks
the host customization path. Try P1 on a fixed map before P2 proposes
displacement. S1 to S3 gate durable edits. S4 qualifies Map integration.
Keep S5 as experiments after the simpler paths have a baseline.

### F1. Enlarge a selection

**Done when** pointer, keyboard and multiple selection change only the
selected appearances. At 1× the picture matches the ordinary frame. At a
larger scale, picking in the added area, labels, accessibility rectangles
and link ends all agree with the picture. Deselecting restores the frame
with no solve, content reflow, checkpoint write or diff. Cover a repeated
source, pinned item, crowded pair, assigned cell, size-encoded mark, clipped
edge, tilted camera and reduced motion. Verify that a different pane never
changes scale.

### F2. Compare and dismiss

**Done when** two simultaneous Focus sessions over a shared scene can
gather and drag the same neighbour independently. Original and reference
are separately addressable with no new scene slot. Closing either session
preserves the latest base, folds, score, holds and seeds byte for byte
except for explicitly committed commands. Test link alone, link and drag
in both orders, Show on map, rejected moves and a repeated-source sibling.
Verify that a new appearance receives a fresh key and an ordinary undo
removes only that appearance. Delete a target while pressed, rebind and
replay a late event. It must not reach a surviving copy.

**Fold check.** Several hidden links give one stand-in. Peek, Enter and
Back preserve the parent scene, including summary folds. Expanding on the
map requires its own request. Check both keyboard and pointer paths.

### F3. Compose Focus in place

Build each effect behind its own control. Replay the same inspection
sequence with all eight on/off combinations, at 1× and enlarged. Use two
panes, a repeated source, a fold, a remote neighbour and a nearby
unrelated item. With all three off, match F1 at the chosen scale.

**Done when** these checks pass in standard and adaptive Map detail.

- **Peripheral vision.** Select Tides, pan slightly, follow the distant
  neighbour and clear selection. Stable landmarks survive where they fit.
  Every simplified target can still be reached and identified. A folded
  neighbour counts once. No unauthorised member changes the visible count.
- **Semantic magnification.** Cross a size threshold in both directions,
  hold still and exhaust live seats. No flicker or feedback. Check explicit
  activation, late delivery and withdrawal. Both panes keep their own
  detail choices and only the admitted target can accept live input.
- **Afterglow.** With a fake clock, inspect A then B then A, hover C and
  check that only B has a trace. Advance past expiry and check that no
  trace or scheduled wake remains. Test eviction at capacity, zero duration,
  reduced motion, sleep, deletion, recompile and Leave focus. The effect
  writes no visit log and leaves retained attention unchanged.
- **Together.** Reverse the order of enabling effects. Given identical
  inputs and inspection times the frames agree, including picks and
  accessible names. Change a root during recompile and follow shared-view
  D12. No base writes or solve. Reuse the [S4 frame limits](#s4-prove-local-work-on-map).
  Track updated bounds, label changes and wakes. Fading one trace must
  not rescan the graph.

### F4. Customize a pane and reuse a style

**Done when** a person can inspect a card, change its outline in a control
and in text, dock its details and turn off growth while keeping afterglow.
Check preview, Cancel, Apply, undo, restart, inherited values and keyboard
reset. Confirm the second pane follows only the shared edits. Import a
preset into a host lacking one role. Explain the fallback, preserve the
unrecognized setting and check the supported parts on native and web.
A malformed value, an inaccessible colour pair or a missing slot must
leave the interface operable. Inspect the saved preset for private state.

Scenograph can test this with a small host supplying two sets of roles,
budgets and resolved styles. Record Turnstone and swatch acceptance with
their owners. A passing scene test alone does not qualify an app editor.

### P1. Find space first

**Done when** every accepted placement on the fixed path leaves all old
transforms bit-identical and has zero relaxation steps. An independent
checker verifies padded bounds and the chosen routing rule under
[shared view D13 and D15](2026-12-25_shared_view_plan.md#decisions).
Unrelated arrivals leave old positions fixed. Directly linked pairs
remain exempt from mandatory clearance. Test every parent with one, four
and eight additions. Repeat with mixed-size cards, dense hubs, repeated
batches, a pinned wall and a group with no legal position. Record success
by search distance, maximum link length, crossings, refusals, index work
and elapsed cost. Search failure leaves no partially placed batch.

Include [shared view F49](2026-12-25_shared_view_plan.md#findings).
Add an unrelated page while the selection has an overlapping neighbour.
Repeat with no selection and with a gathered comparison. Taking the
current selection as a search hint must never itself authorize moving
an existing page.

### P2. Switch policies safely

**Done when** three panes on the same graph show different placement
behaviour. Moving a Workbench reference changes only that pane. An Atlas
insertion keeps old positions when there is room. Living map responds to
forces, then returns to current solved positions with motion off. Exercise
Enlarge and Gather in each. Switch policies with an active drag, undo a
confirmed map edit, deny an edit and reopen an existing saved map. No
switch implicitly writes positions. Pause, resume, removal and a stale
sample cannot change an authored coordinate or revive a retired target.

### S1. Protect edits before moving anything

- In [Focus](../../../crates/scenery/src/focus.rs), carry the view, epoch,
  origin and revision for each request. Convert an explicit **Move here**
  through the presented frame into the item's space. Take locked components
  from current authoritative placement. Refuse a stale or non-invertible
  target. Apply once on host acceptance. Dismissing Focus writes nothing.
- In [refresh](../../../crates/scenomise/src/incremental.rs), decide
  eligibility **before** copying any survivor. Require an arrangement
  supporting incremental movement, compatible arrangement parameters,
  frame and spaces, a matching source and qualified key, and unchanged
  placement inputs for each reused coordinate. Start with the supported
  Spiral insertion path. Use the ordinary compiler result and route the
  current relationships on unsupported or ambiguous edits. Check both
  `ProjectionCompiler` and `HostDatasetV1`, including edits that add no items.
- Resolve pins and axes before seeding, shifting fold members or applying
  forces. A pin is fixed from the first write. Anchored items finish at
  their original targets. A zero-step solve cannot bypass either rule.
  Preserve untouched pins and checkpoints through cancel, exit and undo.

**Done when** an explicit vertical move preserves the encoded x through
exit, a geographic edit matches a fresh projection, and a pinned
new child stays at its target. Repeat with both axes locked, a changed
source under the same key, a deleted sibling, a relation-only edit and two
views editing the same scene. Exiting an idle view cannot revert another
view's edit. Reordering or inserting an earlier key cannot redirect a pick.

Keep dense compiler indices separate from
[Scenotime's stable slots](../technical_architecture/2026-07-22_scenotime_epoch_diff_note.md).
Translate at publication, append and tombstone within an epoch, or start
a new epoch if that mapping cannot be proved. Shared-view D2 governs
remote carry. [Occurrence pins](2026-12-21_occurrence_pins_plan.md) owns
persistence, precedence and reader refusal. Retain the full snapshot
fallback for changed hold reports until peers support a compatible diff.

### S2. Bound each edit and make it reversible

Stage a change against one base revision. Use the same placement calculation
for preview and apply. Record touched occurrences, old and new local
transforms, fold changes and displaced bystanders. Let the host validate
and commit the change once, or discard it. Rebuild affected bounds and
routes on apply and undo. The host owns history.

- Filter candidate scoring, corridors, forces, residual separation and
  diagnostics by the same space and interaction rules. Default to separate
  spaces. Any declared cross-space operation needs a common frame and a
  valid inverse. Layer contact permissions are supplied by the host.
  Paint order and camera visibility cannot grant contact.
- Compute the movable set from the pre-solve geometry and the new placements.
  Freeze the exterior during **every** pass. Include any corridor shifts in
  the declared edit region before moving blockers. A wider attempt needs
  an explicit policy and a new solve from the same baseline.
- Report requested and used bounds, moved identities, affected relations,
  and unresolved pairs with reasons. Distinguish a proven fixed conflict
  from an exhausted search. On failure preserve the prior valid scene and
  return the conflict to the caller. Density alone cannot establish fit.

**Done when** the four-card boundary case preserves the exterior exactly,
including when it returns a conflict with no partial write. Two spaces with
identical local positions match their isolated runs. Repeat with isolated
layers and a boxed-in fold. Expanding and undoing restores hidden and
visible transforms, fold membership, bounds and routes. A cancelled
preview changes no saved state. Refuse a stale undo that could move
another occurrence.

### S3. Check real card sizes, including linked pairs

For two axis-aligned placed bounds, use their actual centres and summed
half-extents `X = (wa + wb)/2`, `Y = (ha + hb)/2`. Along a unit direction
`u`, first contact is `min(X / |ux|, Y / |uy|)`. Skip a zero component.
For coincident centres choose a deterministic permitted separation axis.
For an axis clearance `g`, add it to both X and Y before division. This
defines rectangular padding. A spring target alone cannot enforce it.

Use transformed bounds conservatively for rotated marks. Keep the existing
meaning of `rest_length` for existing callers. Try the new gap in incremental
placement first. Test actual intersections independently of springs and
edge existence. Apply the clearance gate to non-linked obstacles. Report
linked intersections separately for information. Under shared view D15
they cannot force displacement or fail a placement. Measure content again only
when its inputs change. Recheck local clearance when measured size changes.
Camera zoom and a switch of visible representation leave the base intact.

**Done when** the same independent rectangle check passes on horizontal,
vertical and diagonal pairs, mixed sizes, rotated bounds, coincident centres,
and reports the linked case in Findings separately. A 220 × 40 card and a 40 × 220 card
require about 183.85 units at 45 degrees before padding. Check impossible
fixed pairs produce a report. Repeat the original displacement tests with
actual settings recorded and with larger cards.

### S4. Prove local work on Map

Index placed bounds per space. Compare a uniform grid with a tree of
axis-aligned bounding boxes on mixed sizes before choosing one. Query movable
items plus fixed obstacles within interaction reach. Include distant
endpoints of active springs and long segments crossing the edit. Requery
when movement reaches the search boundary. Use stable pair order and retain
a brute-force reference with identical constraints. Keep layout queries
separate from screen picking.

Propagate the changed set through routing, bounds and scene publication.
Include routes affected by a moved obstacle even when both endpoints stayed
put. Invalidate the full dependent region when a form needs it. Measure
compilation, indexing, solve, routing, publication and frame construction
separately. Count candidates and full scans, including index maintenance.

**Done when** the indexed and reference paths agree on deterministic edits
and randomized replays, including folds, removals and changes of size.
Patching and rebuilding the view from the same solved scene agree. Under
shared-view V3 and V4, verify that Focus traversal reaches the visible
occurrences in reading order and toggling motion preserves solved targets.
Discard stale samples after removal or rebinding. Use the
[shared view V6 gate](2026-12-25_shared_view_plan.md#v6-map) and
`graphshell/design_docs/graphshell_docs/implementation_strategy/2026-12-23_large_maps_plan.md`.
At 10,000 pages on the M4, both paint paths must stay under 8 ms for rest,
pan and zoom, and under 16 ms for selection or a title/page edit plus its
frame. Record the 100,000-page results separately. A solver microbenchmark
cannot qualify a frame.

### S5. Compare placement choices on the same edits

Keep the current single-anchor fan as a control. Compare a deterministic
two-anchor midpoint and multi-anchor weighted centre with the first-endpoint
rule. Try interpolation for a new chain between surviving anchors. For a
component without survivors use the arrangement's own placement. Compare
sideways and forward corridor shifts using the same permitted pockets.

**Done when** permuting unordered inputs gives identical placements by
occurrence key. Record displacement fraction, maximum shift, anchor distance,
crossings, overlaps, conflicts and cost on fans, bridges, chains and repeated
insertions.
Keep insertion at or below 25% and unfold at or below 45% of existing
unpinned items moving over 1 px on the original fixtures. Adopt a change
only where the target workload improves without breaking S1 to S4. Keep
automatic global tidying out of the insertion path.

### Research behind the tests

- [Moscovich et al., Topology-Aware Navigation in Large Networks](https://www.moscovich.net/papers/moscovich_toponav_chi_2009.pdf)
  describe Bring & Go. Test bearing-preserving references against Enlarge
  alone for finding a neighbour, comparing two pages and returning to the
  original. Measure task time and mistaken targets separately.
- [Dwyer, Marriott and Stuckey, Fast Node Overlap Removal](https://people.eng.unimelb.edu.au/pstuckey/papers/gd2005b.pdf)
  separate constraint generation from minimizing movement. This suggests
  testing feasibility independently of the displacement score.
- [Gansner and Hu, Efficient, Proximity-Preserving Node Overlap Removal](https://emden.github.io/_pages/Documentation/GH10.pdf)
  give the combined rectangle test in equation 5 and show why proximity
  edges can miss collisions. S3 takes that test without requiring a global
  stress solve.
- [Box2D's dynamic tree](https://box2d.org/documentation/md_collision.html)
  provides a reference for querying changed bounds. S4 compares the index
  on this workload before introducing any dependency.
- [Archambault and Purchase, The “Map” in the mental map](https://doi.org/10.1016/j.ijhcs.2013.08.004)
  distinguish orientation tasks from other graph tasks. In the Map walkthrough
  ask someone to return to a known neighbour and retrace a route after an
  insertion. Record wrong targets and loss of place alongside displacement.

## Findings

**2026-12-28.** [AttentionBook](../../../crates/scenograph/src/attention.rs)
retains a deselected occurrence until dismissal or another state change.
That is distinct from a timed inspection trace. The
[representation ladder](../../../crates/scenograph/src/presentation/ladder.rs)
already considers screen dimensions, zoom, recency and focus. Its default
can choose a live pane on focus. [Choices and Seats](../../../crates/scenery/src/choice.rs)
remember detail by instance and bound costly slots. F3 needs a host
activation check. F2 needs independent choices for temporary appearances.
The [presentation rules](../../../crates/scenograph/src/presentation.rs)
already report winners and traces. Effects on representation, node marks
and details can affect measurement. Reuse those explanations and keep
transient overrides on the view side of that boundary.

**2026-12-28.** `turnstone/src/chrome.css` consumes named properties.
`turnstone/src/ui/themed_sheet.rs` uses Tabard stylesheets, while
`turnstone/src/map_theme.rs` derives a canvas theme from the presentation's
palette and gated roles. A CSS change therefore needs an explicit mapping
to affect a map mark. Cambium's control token tables already supply
settings rows and overrides. `cambium/ports/tabard/workshop/README.md`
describes an embeddable workshop with a graph swatch. F4 can test a small
set of roles before extending it to more surfaces.

**2026-12-25.** [Attention](../../../crates/scenograph/src/attention.rs)
already distinguishes selected occurrences from foreground pins.
[Focus](../../../crates/scenery/src/focus.rs) currently copies visible homes,
parts ambient items and writes coordinates on exit. Its existing
[helpers](../../../crates/scenery/src/focus/helpers.rs) redirect folded
members only when the stand-in is a member. F1 can use selection directly.
F2 also needs summary targets and independent identity for each reference.

**2026-12-25.** The [fixed placement experiment](../../archive_docs/receipts/2026-12-24_spatial_stability_plan_receipts.md#2026-12-25-fixed-placement-experiment)
found nearby space for individual additions on both uniform fixtures.
Requiring clear straight links made larger batches harder to fit. P1 must
measure link quality and crowding alongside movement.

**2026-12-25.** The [public API probes](../../archive_docs/receipts/2026-12-24_spatial_stability_plan_receipts.md#2026-12-25-placement-and-focus-probes)
reproduced these cases outside the existing suite. The first three are the
starting regression tests.

| Case | Observed behaviour and cause |
| --- | --- |
| Encoded drag | [`drag` and `exit`](../../../crates/scenery/src/focus.rs) preserve a locked axis from the ring slot, then write it into the base. The [test](../../../crates/scenery/src/focus/tests.rs) only rejects the requested x |
| Geographic update | [`refresh_compiled_projection`](../../../crates/scenomise/src/incremental.rs) copies old positions before checking for additions. An edited coordinate reaches the score while the old position survives in the scene |
| Pinned newcomer | [`seed_neighbors_in_arc`](../../../crates/scenomise/src/incremental.rs) writes all supplied neighbours before relaxation enforces holds |
| Session lifetime | [`exit`](../../../crates/scenery/src/focus.rs) writes old homes over newer base edits. Marking a link alone commits the temporary slot as documented |
| Fold history | [`undo_fold`](../../../crates/scenery/src/focus.rs) restores the fold list while revealed members keep their displaced coordinates |
| Separate spaces | [`incremental_forces`](../../../crates/scenomise/src/relax.rs) compares local coordinates across spaces. Distant world positions repel |
| Frozen boundary | [Residual cleanup](../../../crates/scenomise/src/relax/geometry.rs) releases exterior seeded items after pass 24. This violates the stated zero-drift condition |
| Linked cards | [Cleanup](../../../crates/scenomise/src/relax/geometry.rs) and [the overlap counter](../../../crates/scenomise/src/incremental.rs) both skip linked pairs. Larger cards can intersect even when the existing metric passes |

The [current defaults](../../../crates/scenograph/src/spatial.rs) differ from
those recorded in the original benchmark. Preserve the historical receipt
and rerun before attributing a performance change to a new solver.
For host policy see `turnstone/design_docs/2026-12-20_simulation_layers_design.md`
(D67) and `turnstone/design_docs/2026-12-22_connections_and_preview_plan.md`
(D2). The present [delta builder](../../../crates/scenotime/src/delta.rs)
declines changed hold reports as the occurrence-pin plan anticipates.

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
- **2026-12-25.** Reproduced placement and Focus failures and added the
  follow-up targets S1 to S5. This pass left the runtime unchanged.
- **2026-12-25.** Recorded D5, revised the Focus, placement and fold
  targets, and linked the shared view checks. Added fixed-placement
  evidence. The runtime still implements the December 24 behaviour.
- **2026-12-28.** Recorded D6, composed the three effects and added F3
  and F4. Aligned the proposal with Map's Focus commands and recompile
  rules. The user styling and layout examples remain design work.
- **2026-12-30.** Aligned P1 and S3 with shared view D13 and D15 on
  unrelated arrivals and the linked-pair clearance exemption.
