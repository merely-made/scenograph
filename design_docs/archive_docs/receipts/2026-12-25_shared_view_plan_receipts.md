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

## V2. Paint and slots, and V3. Gestures and traversal

2026-12-25, O-PC (Windows), stable toolchain, debug profile.

- `cargo test -p scenery`: 114 passed. With `--no-default-features`, which
  leaves out the 14 focus and paint tests: 100 passed.
- The same 114 tests as `wasm32-wasip1` under Node 24, through
  `scripts/wasi-run.mjs`: 114 passed. This is the web's arithmetic without a
  browser or its events.
- `cargo check -p scenery` for `wasm32-unknown-unknown` and `wasm32-wasip2`,
  with and without default features: all finish.
- Picture: `Code/testing/scenograph/2026-12-25-shared-view/gallery.png` on
  O-PC, from the `gallery` example. Every standard mark, link stratum, region,
  backdrop, matrix cell and fold; the same scene turned and tilted; and a scene
  inside a document inside a scene, once upright and once turned.

| Condition | Test |
| --- | --- |
| Every standard part paints from the scene alone | `paint::tests::seen::every_standard_part_shows_from_the_scene_alone`, judged from rendered pixels |
| Scene and document nesting, both ways and two deep | `gesture::tests::nested`, `paint::tests::layers::a_frame_inside_a_frame_keeps_its_layers_and_every_clip`, and the picture |
| Assigned and measured reflow | `slots::tests::measured_content_resizes_its_item_and_assigned_content_does_not`, `zooming_changes_the_scale_and_never_the_allocation` |
| Page scroll against scene pan and zoom | `nested::a_page_scrolls_to_its_end_and_then_the_scene_zooms` |
| Clipping | `seen::refused_content_leaves_no_pixel_behind` counts exactly the slot's 400 pixels of a larger page |
| Capture loss | `nested::a_page_that_loses_the_pointer_is_told_and_the_next_press_is_new`, `a_page_whose_item_goes_away_is_told_once` |
| Keyboard traversal through a page | `nested::the_keyboard_goes_into_a_page_through_it_and_out` |
| Stale callbacks | `slots::tests::a_new_epoch_shows_nothing_until_the_host_is_asked_again`, `nested::a_page_moved_to_a_new_binding_does_not_get_the_old_drag` |
| Refused content paints nothing and hears nothing | `seen::refused_content_leaves_no_pixel_behind`, `slots::tests::a_slot_that_stops_being_allowed_shows_and_hears_nothing`, `nested::a_page_withdrawn_mid_drag_hears_nothing_more`. Each first shows the content or input arriving |
| Overlaps paint in depth order | `seen::seated_content_and_plain_bodies_cover_each_other_by_depth` |
| What is shown is what a click reaches | `seen::a_click_reaches_what_the_screen_shows_at_every_density`: rendered pixels against picks at 0.75, 1, 1.5 and 2 |
| One script, the same requests | `script::a_recorded_script_asks_for_the_same_on_every_host`: a digest of every bit, the same natively and as WebAssembly |
| Settings change the requests | `gesture::tests::settings_change_what_input_asks_for` and its neighbours |
| Every item reachable, in the reader's order | `keys::stepping_visits_what_a_screen_reader_reads_in_its_order`: 50 scenes |

Not run: the handler inside a real browser or a real window, which needs a
consumer (V6 to V8). That the defaults match Map rests on reading Map's code
until Map runs on them.
