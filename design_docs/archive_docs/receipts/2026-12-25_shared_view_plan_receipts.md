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

## V4. Motion: the adapter

2026-12-25, O-PC (Windows), stable toolchain, debug profile with Seiche and
rapier optimised.

- `cargo test -p sceneshifter`: 15 passed. The same 15 as `wasm32-wasip1` under
  Node 24: 15 passed.
- `cargo clippy -p sceneshifter --all-targets`: no warnings.
- `cargo check -p sceneshifter` for `wasm32-unknown-unknown`, and for
  `wasm32-wasip2` without default features: both finish.

| Condition | Test in `sceneshifter` |
| --- | --- |
| Seiche on and off keeps ids, targets and authored places | `motion_is_an_overlay` |
| Pin, release, pause and restore follow the role | `each_role_says_where_a_body_ends`, `a_dropped_body_goes_where_its_role_says_and_nothing_is_saved`, `a_hold_the_scene_was_solved_with_is_the_bodys_role` |
| A sample from before a rebind or a removal is discarded | `a_sample_from_before_a_rebind_or_a_removal_is_discarded`, and across a worker `a_late_answer_from_a_worker_moves_nothing` |
| Supplied keys repeat a layout | `supplied_keys_repeat_a_layout_whatever_order_the_scene_lists_items_in`. This is the adapter alone, not Map's recorded layouts |

### A `Shifter` against `PhysicsBoard`

2026-12-26, O-PC (Windows), debug profile, in `mere-cartography` with features
`canvas,physics-engine`: `canvas::tests::shifter_matches_board`, 3 passed.

- 23 items in four groups with 24 links, for 500 frames each. The 12 laws,
  Springs with each of the 8 overlays, and one mix; each under the three roles,
  with no axis, one axis and both axes encoded, with and without a drag: 378
  runs. Every position and every answer to "still moving" is the same bits.
- The menu the board advertises equals `scene_motion::scene_actions`.
- Control: another law, and one missing link, are each reported as different.
- F17: Springs set after each of the other 11 laws. The shifter rests after 359
  frames every time. The board does after 7, and after Orbit, Kinds, Flock and
  Sync it had not in 2,000.

Commit graphshell `d09057756`. All of Cartography with those features: 811
passed and 19 ignored in the library, 5 in `forme_region`. `cargo check` with
default features, with `canvas`, with `canvas` for `wasm32-unknown-unknown`, and
of `graphshell-host` finish. Other builds held the processor at 100%, and there
`speed::fast_forward_on_the_canvas_stops_at_the_budget_and_reports_the_speed`
failed most runs and `a_resting_map_reads_no_positions_and_wakes_for_a_command`
failed one of two suite runs. Both compare with the clock or a worker. The 811
are from the test process at high priority, where each also passed five times
out of five alone.

Not compared: items arriving or leaving, a pause, and the graphics device.

Open in V4: `PhysicsBoard` still exists with its callers in `graphshell-host`,
Woodshed and Turnstone, and Map's recorded layouts have not run on the adapter.

## V5. Depth

2026-12-25, O-PC (Windows), stable toolchain, debug profile.

- `cargo test -p scenery --features spatial`: 121 passed. With default features:
  114 passed. With `spatial` and nothing else: 107 passed. The 121 as
  `wasm32-wasip1` under Node 24: 121 passed.
- `cargo check -p scenery` for `wasm32-unknown-unknown` with `spatial`, and for
  `wasm32-wasip2` without default features: both finish.
- Picture: `Code/testing/scenograph/2026-12-25-shared-view/hill.png` on O-PC,
  from the `hill` example. Five cards around a hill at four turns of the
  camera, with a mark on the red card's middle that is green where a click
  there selects it and black where it does not.

| Condition | Test |
| --- | --- |
| Flat and tilted picks agree with what is painted | `hit::tests::the_pick_is_the_last_item_painted_in_a_thousand_scenes` (V1), `paint::tests::seen::a_click_reaches_what_the_screen_shows_at_every_density` (V2) |
| Spatial picks agree with what is painted | `spatial::tests::a_pick_names_what_the_picture_shows`: 12 seeded scenes on rolling ground, over 200,000 pixels. Pixels beside an edge are left out |
| A raised card in a tilted view is clicked where it shows | `spatial::tests::a_raised_card_in_a_tilted_view_is_clicked_where_it_shows` |
| A hill hides a card, a click there gives the ground, and the card answers after the camera turns | `spatial::tests::a_hill_hides_a_card_until_the_camera_turns` |
| A partly covered card answers only where it shows | `spatial::tests::a_partly_covered_card_answers_only_where_it_shows` |
| Lift and elevation stay separate | `spatial::tests::lift_and_elevation_stay_apart` |

Not run: a renderer on a graphics device. Isometer's terrain belongs to the
depth plan and plugs into the same interface (D3).

## V6. Map, before any change

2026-12-26, iMac M4, graphshell `ab1e70056`, release profile, from `host`:
`CARTOGRAPHY_SCALE_SIZES=1000,10000 cargo test --release -p mere-cartography
--features canvas,physics-engine,gpu-nodes --lib -- --ignored --nocapture
frame_cost_by_map_size`. One run. The load average was 19 as it ended, part of
it from this build. Milliseconds at 10,000 pages, whole map in view, beside the
large maps receipts of 2026-12-23, whose load fell from 25 to 8 with another
build active.

| step | default, 12-26 | default, 12-23 | GPU, 12-26 | GPU, 12-23 |
| --- | --- | --- | --- | --- |
| rest | 3.1 | 5.9 | 0.21 | 0.46 |
| pan | 3.3 | 8.0 | 1.3 | 1.2 |
| zoom | 4.6 | 7.9 | 0.68 | 0.75 |
| select | 4.0 | 10.0 | 1.3 | 2.2 |

An edit and its next frame, with about 300 pages in view: a new title 0.001 and
0.30, a new page 0.51 and 0.83. The cause of the gap between the two days was
not looked for. Full output on O-PC:
`Code/testing/scenograph/2026-12-26-map-before/m4-frame-cost.txt`.

### 2026-12-26, quiet M4 baseline

Same release binary at graphshell `ab1e70056`, same command, five runs
without a rebuild. One-minute loads at entry: 2.86, 2.67, 2.80, 2.61,
2.40. No cargo or rustc at entry. Medians at 10,000 pages in ms:

| Step | Default | GPU | Limit |
| --- | ---: | ---: | ---: |
| Rest | 3.2 | 0.20 | 8 |
| Pan | 3.0 (2.8 to 3.6) | 0.41 | 8 |
| Zoom | 3.0 | 0.66 | 8 |
| Select | 3.8 | 1.1 | 16 |

Source on O-PC: `Code/testing/scenograph/2026-12-26-map-before/m4-frame-cost-quiet.txt`.
This does not explain the earlier 8.0 ms or replace a paired V6 measurement.

### 2026-12-26, remote reader before migration

O-PC, Turnstone `58b86b71`. Compiled the key expression extracted from
`web_tree/remote.rs::board_semantics` with rustc, edition 2024. For visible
ids `["1", "fold:0"]` it emitted `[1, 1]` and failed the uniqueness assertion
(F6). This exercises the mapper, not a browser.

### 2026-12-26, Map and remote board before migration

O-PC, graphshell `17a439675` with the new assertions, from `host/`.
Logs under `Code/testing/scenograph/2026-12-26-callers/`:

- `old-cart.txt`: `cargo test -j 3 -p mere-cartography --features canvas,physics-engine --lib -- a_nearer_body lifted_billboard_center board_law_positions --nocapture`.
  The nearer body took the click but painted at index 3, the farther red
  face at 13 (F3). The requested zero seats are clamped to one by
  `set_max_dom_gnodes`; this was a seated face over a direct body. The
  described centre was
  (281.98657, 280.1472), the painted and picked one (281.98657, 160.14719)
  (F4). The third test passed and recorded all twelve laws' position
  digests on Windows, 23 cards for 500 frames per law.
- `baseline.txt`: `cargo test -j 3 -p graphshell-host --features board --lib -- nested_space_places --nocapture`.
  The card was at (10, 20), not (110, 70) under the translated space (F5).
  That first assertion stopped the test before the fold check.

### 2026-12-26, shared leaf coordinates

O-PC, `cargo test --offline -p scenery -p sceneshifter -j 3 --features scenery/spatial --no-fail-fast`:
124 Scenery and 15 Sceneshifter tests passed. The three new tests cover
a panned non-square leaf with anchored zoom, a flat axis and empty input,
and an off-centre polygon with two ancestors, scale and singular-transform
rejection. `cargo check --offline -p scenery --no-default-features` passed
for `wasm32-unknown-unknown` and `wasm32-wasip2`. These are compile checks,
not host parity.

Logs in the same callers folder: `unit.txt`, `shared.txt` and `shared2.txt`.
The first suite could not compile the gallery: the local Netrender resolution
`e9620da7` lacked `FontResource.axes`. Refreshing `paint_list_api` from the
declared main branch gave `5296b447` and the suite passed unchanged.

### 2026-12-26, V4 caller work in the O-PC checkout

These runs are worktree evidence, not a consumer release. The Graphshell
base was `569f0a6d3` with concurrent edits. Logs are under
`Code/testing/scenograph/2026-12-26-callers`.

- `cart1.txt` and `probe.txt`: caught the fixed-size conversion and the
  seated/direct overlap (F23, F25). The former uses screen sizing now.
  Direct cards beyond the frontmost seat paint after that seat's face.
  This does not order multiple overlapping seats or the GPU tier (D5).
- `cart3.txt` and `board4.txt` could not compile Mere `ed1c6a28` with
  the older Oxigraph `3dee8937` after a concurrent resolution change.
  Refreshed the existing branch with `cargo update --offline -p oxrdf`
  in `host` to `79284b73`.
- `cart4.txt`: `cargo test --offline -j 3 -p mere-cartography --features canvas,physics-engine --no-fail-fast`
  with three test threads. 813 library passes, one speed budget failure
  (frame 16: 3.587 ms against 2.0096 plus 1.2093), 19 ignored. All five
  `forme_region` integration tests passed. The three other integration
  targets had zero tests under these features. Rustdoc reported E0463 for
  seven dependencies.
- `cart4-high.txt`: repeated the entire same library executable at High
  priority with four test threads. 814 passed, 19 ignored. Includes F3
  (one seated and one direct body), F4, paused grabs, stale samples after
  reusing a card name, the twelve 500-frame Windows records, and all 30
  supplied-key strategy hashes on the two fixtures. Those hashes check
  solved targets and the supplied key mapping in reverse insertion order;
  they do not exercise Map's runtime movement or D9.
- `board2.txt` is excluded: another commit's hook hid the tracked edits
  during the test, leaving 15 old tests. `board3.txt` ran 20. Nested card
  and summary placement, disjoint item and fold keys, clicks, keyboard,
  motion and cancel passed. D2 correctly rejected a duplicate source;
  the test expected it to be unique (F24). The revised control distinguishes
  ambiguity on each side from an unambiguous reorder.
- `board7.txt`: after graphshell `136594fdf`, from `host`, `cargo test --offline -j 3 -p graphshell-host --features board --lib -- board::`.
  All 20 passed, including the five new tests and the D2 positive and
  negative controls. The paint/pick/semantic comparison changed viewport
  dimensions, rejected +3 px and stale frames and used the library's
  keyboard input. It is not native and web device-scale parity. The client
  still has to route input. `board5.txt` and `board6.txt` likewise ran only
  15 tests (F26); `board1.txt` was a compile failure.
- `gpu2.txt`: `cargo test -j 3 --offline -p mere-cartography --features canvas,gpu --test physics_device -- --nocapture --test-threads=1`.
  NVIDIA GeForce RTX 4060 Laptop GPU. The card Shifter used the device
  for 48 of 60 steps and reported zero mismatches or failures. The
  offloaded Canvas saw zero replies before its deadline. `gpu-high.txt`
  reran the same three tests at High priority: 3 passed, the offloaded
  Canvas saw 70 and 78 replies, and the card Shifter used 49 device steps,
  11 CPU steps, zero failures and zero mismatches. The earlier `gpu.txt`
  was the old implementation during a hook and is not counted.
- `docs.txt`: with the refreshed checkout, `cargo test --offline -j 3 -p mere-cartography --features canvas,physics-engine --doc`
  passed the separate rustdoc compilation (zero examples). This supersedes
  the earlier missing-crate result, not the earlier timing failure.

Graphshell `ce224b0b7` publishes only the independent F4 reader correction
and regression assertion. The caller replacement has not been pushed: Turnstone and Woodshed must
build against it together with their view changes. The tests above do not
establish a V6 after measurement, V7 application delivery or V8 host parity.

### 2026-12-26, paired caller builds on O-PC

Local Cargo configuration under `Code/testing/scenograph/2026-12-26-callers`
patches the git sources of Graphshell and Cambium to their matching working
packages, not the Scenograph packages. The Git branch dependencies remain
in the manifests. Graphshell base `98a90886e`, Cambium `9a958ff7`, Turnstone
`d62fd2fc`, Woodshed `8d59b191`, with concurrent changes. The eight swatch
repositories were found by searching Rust callers, including
`GraphCanvasSwatch` and `graph_canvas_swatch`, in the engine inventory.

- `tw1.txt`: from Turnstone with `--config <callers>/turnstone.toml`,
  `cargo check --offline -j 3 -p graphshell --target wasm32-unknown-unknown --no-default-features --features web` passed. This builds the port, not the app.
- `tw2.txt`, `tw3.txt`: from `turnstone/ports/graphshell/web` with
  `--config <callers>/web.toml`,
  `cargo check --offline -j 3 -p graphshell-web --target wasm32-unknown-unknown --features remote-cards-receipt`.
  First failed on three missing `blake3` references in concurrent
  `document_parts/accessible.rs`. The parent manifest acquired the wasm
  dependency during that work. The repeat compiled the web application
  including the remote input path. This predates the last practice control
  changes. Neither run launched a browser.
- `w1.txt`: updating just `sceno` on Woodshed's older resolution failed:
  Cambium `ac9cf4cc` requested the removed `scenomise/authoring` feature.
  Resolving the pair together with `cargo update --offline --config <callers>/woodshed.toml`
  succeeded. Both application locks at the paired check contained one copy
  each of sceno, scenotime, scenograph, scenomise, scenery and sceneshifter
  from Scenograph `eb7f617`.

### 2026-12-26, Woodshed Stage and displayed board

- `w2.txt`, O-PC, Woodshed root, `cargo test --config <callers>/woodshed.toml --offline -j 3 -p woodshed-views --lib stage::`.
  304 passed, 51 filtered. Includes all four `overview_dynamics::tests`,
  `clamped_wheel_keeps_an_off_centre_target_at_both_limits`,
  `sparse_items_use_the_scaled_footprint_in_the_parent_space`,
  `stage_graph_pan_and_zoom_stay_view_local_and_bounded`, the raw wheel
  test and the hit/face comparison for Overview, Related and Relationship.
  The compile log names local mere-cartography, Cambium and Sprigging.
  This is a library test, not a headed or browser run.
- `board8.txt` excluded (F26). Graphshell's concurrent pre-commit hook
  temporarily exposed the old `PhysicsBoard` import to the compiler after
  local Cartography had compiled with `CardMotion`. E0432 in board.rs.
- `shared3.txt`, O-PC, `cargo test --offline -j 3 -p scenery --features spatial -p sceneshifter --lib`.
  With comparable `UnitFrame`: 124 and 15 passed respectively.
