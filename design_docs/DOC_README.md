# Scenograph design docs: index

This is the canonical index of this repository's active design documents
(`DOC_POLICY.md`, core section 6).

## Working principles

- Read this file first, then [`DOC_POLICY.md`](DOC_POLICY.md), before starting work.
- The scene contracts stay free of a view, an editor, a GPU and physics. A
  consumer of the projection wire takes `sceno` and `scenotime` and nothing else.
- Keep wire formats, version refusals and saved recipe identifiers stable. A
  format change needs its own plan.
- This repository takes nothing from Cambium, Inker or Graphshell
  (`scenograph-engine D6`). Undo, panels and saving over a draft are Cambium's
  `projection-editor`. Do not add an edge back.
- `PROJECT_DESCRIPTION.md` does not exist yet.

## Index of active documents (`scenograph_docs/`)

- [Scenograph engine](scenograph_docs/implementation_strategy/2026-12-19_scenograph_engine_plan.md): **in progress, 2026-12-21**; layout and presentation as a peer of Genet, host-supplied content, the optional Seiche adapter, the repository split and its consumer inventory.
- [Occurrence pins](scenograph_docs/implementation_strategy/2026-12-21_occurrence_pins_plan.md): **plan, 2026-12-21**; pinning one appearance of a repeated source, its precedence over the source pin and the score format change.
- [Spatial stability and reversible focus](scenograph_docs/implementation_strategy/2026-12-24_spatial_stability_plan.md): **landed, 2026-12-24**; low-displacement neighbor insertion and fold corridor expansion over seeded items, paired with view-ephemeral neighborhood focus outside `SeedBook`.
- [Shared view](scenograph_docs/implementation_strategy/2026-12-25_shared_view_plan.md): **in progress, 2026-12-27, V1 to V5 built, card callers, anchored Zoom, Isocosm and Mere-view moved, Map occurrence, stability, stacking and M4 timing checks passing, V6 to V8 open**; the runtime for `scenery` and `sceneshifter`: one geometry for paint, clicks and accessibility, slots, gestures, motion, the spatial renderer interface, and every scene-drawing application moved onto it.
- [Scene contract note](scenograph_docs/technical_architecture/2026-07-22_scene_contract_note.md): note, 2026-07-22; the first `sceno` slice.
- [Scenotime epoch and diff note](scenograph_docs/technical_architecture/2026-07-22_scenotime_epoch_diff_note.md): note, 2026-07-22; scene epochs and diffs.

## Documents in other repositories

- `graphshell/design_docs/graphshell_docs/technical_architecture/2026-12-06_hosting_contract.md` governs hosts, guests, endpoints, carriers and mounts.
- `graphshell/design_docs/graphshell_docs/implementation_strategy/2026-10-28_scenograph_editor_plan.md` governs editing.
- `graphshell/design_docs/graphshell_docs/implementation_strategy/2026-12-16_scene_depth_plan.md` covers depth and elevation.
- `graphshell/design_docs/graphshell_docs/research/2026-08-15_projection_grammar_catalog.md` is the projection grammar catalog.
- `cambium/design_docs/cambium_docs/technical_architecture/2026-09-03_cambium_architecture.md` covers the toolkit that hosts scenes.

Receipts are in `archive_docs/receipts/`.
