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
- Keep selection scale, Focus appearances, afterglow and motion in the
  view. Hosts resolve user styles and authorize durable edits. Only an
  explicit command can apply a comparison position to the map
  (spatial-stability D5 and D6).
- `PROJECT_DESCRIPTION.md` does not exist yet.

## Index of active documents (`scenograph_docs/`)

- [Scenograph engine](scenograph_docs/implementation_strategy/2026-12-19_scenograph_engine_plan.md): **landed, 2026-12-28**; shared view and optional motion adapter in use, nested Genet device and host comparisons, the repository split and its consumer inventory.
- [Occurrence pins](scenograph_docs/implementation_strategy/2026-12-21_occurrence_pins_plan.md): **plan, 2026-12-21**; pinning one appearance of a repeated source, its precedence over the source pin and the score format change.
- [Spatial stability and reversible focus](scenograph_docs/implementation_strategy/2026-12-24_spatial_stability_plan.md): **in progress, 2026-12-30**. Combine peripheral vision, semantic magnification and afterglow, customize styles, enlarge or gather references and choose how each view places new neighbours.
- [Shared view](scenograph_docs/implementation_strategy/2026-12-25_shared_view_plan.md): **landed, 2026-12-28, D1 to D15**; shared geometry, slots, gestures, motion, depth, intake and saved faces across the family callers. V8 compares Windows offscreen and headless Chrome. Composable Focus checks are planned separately.
- [Scene contract note](scenograph_docs/technical_architecture/2026-07-22_scene_contract_note.md): note, 2026-07-22; the first `sceno` slice.
- [Scenotime epoch and diff note](scenograph_docs/technical_architecture/2026-07-22_scenotime_epoch_diff_note.md): note, 2026-07-22; scene epochs and diffs.

## Documents in other repositories

- `graphshell/design_docs/graphshell_docs/technical_architecture/2026-12-06_hosting_contract.md` governs hosts, guests, endpoints, carriers and mounts.
- `graphshell/design_docs/graphshell_docs/implementation_strategy/2026-10-28_scenograph_editor_plan.md` governs editing.
- `graphshell/design_docs/graphshell_docs/implementation_strategy/2026-12-16_scene_depth_plan.md` covers depth and elevation.
- `graphshell/design_docs/graphshell_docs/research/2026-08-15_projection_grammar_catalog.md` is the projection grammar catalog.
- `cambium/design_docs/cambium_docs/technical_architecture/2026-09-03_cambium_architecture.md` covers the toolkit that hosts scenes.

Receipts are in `archive_docs/receipts/`.
