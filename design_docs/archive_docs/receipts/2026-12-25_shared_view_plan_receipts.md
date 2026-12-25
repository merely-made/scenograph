# Shared view plan: receipts

Evidence for [the shared view plan](../../scenograph_docs/implementation_strategy/2026-12-25_shared_view_plan.md),
by feature target. Each entry says what ran, where, and what did not.

## V1. The view core

2026-12-25, O-PC (Windows), stable toolchain, debug profile.

- `cargo test -p scenery`: 71 passed. With `--no-default-features`: 66 passed.
- `cargo check -p scenery` for `wasm32-unknown-unknown` and `wasm32-wasip2`,
  each with and without default features: all finish. Without default
  features the dependency tree holds neither `scenomise` nor
  `paint_list_api`. The tests did not run on a web target.

| Condition | Test |
| --- | --- |
| Projection and inverse within 0.01 px | `camera::tests::projection_and_its_inverse_agree_at_the_limits`: zoom 0.001, 0.1, 1 and 8, tilt 0.05, 0.55 and 1, 17 turns, 40 points each |
| Fit presets give the old numbers | `fit::tests::the_map_preset_gives_the_maps_old_numbers` (Cartography's own framing fixtures and 200 seeded cases), `the_board_preset_gives_the_boards_old_numbers` (200 seeded cases). The old functions are copied into the test |
| Two occurrences are two things | `view::tests::two_occurrences_of_one_source_are_two_things`, `a_reference_dies_with_its_epoch_and_its_view` |
| The pick is the last item painted | `hit::tests::the_pick_is_the_last_item_painted_in_a_thousand_scenes`: 1,000 scenes, over 500,000 pixels, half flat and half turned and tilted. The rasteriser reads the scene tables and shares no code with the view |
| Agrees with `SceneTables::pick` | `hit::tests::an_authored_flat_view_picks_what_the_scene_tables_pick`: 1,000 scenes, 40 points each |
| Patched equals fresh | `view::tests::a_patched_view_equals_a_fresh_one_after_random_edits`: 60 scenes, 25 rounds of edits each |

Arrow keys alone do not reach every item. In one scene of 40 scattered items
they reached 39, because nothing had the last one as its nearest neighbour in
any direction. `next_stop` walks every item and fold in reading order, so the
two together do.
