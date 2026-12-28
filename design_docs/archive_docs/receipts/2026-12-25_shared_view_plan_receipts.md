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

### 2026-12-27, displayed frame and paired consumer gates on O-PC

Logs and local configs remain in `Code/testing/scenograph/2026-12-26-callers`.
Commands used `--offline -j 3`. The configs below apply only to these checks.
The active checkouts contained other work; the counts below are executed
tests, not a claim about entire applications.

- `board9.txt`, Graphshell host, `cargo test -p graphshell-host --features board --lib -- board::`:
  22 passed, 26 filtered. Includes
  `a_release_between_paints_uses_the_displayed_frame_and_a_replaced_scope_does_not`
  and `converting_a_wheel_request_to_a_board_fit_preserves_the_pointer_anchor`.
- `tw4.txt`, repeated the `tw3` application command with `web.toml` after
  the practice sizing and cancellation changes. Passed. Still a wasm
  compile, not a capture.
- `tn1.txt`, Turnstone root,
  `cargo test --config <callers>/turnstone.toml -p graphshell --lib -- canvas_reader::`.
  Concurrent sync edits in Graphshell expected `shared_keys` and
  `PassSharedKey` not present in the git dependency. A guarded source
  also changed during the build. Exclude this run.
- `tn2.txt`, same command with `native-pair.toml` (also matches local
  Mere, including Pandect). 13 passed, 288 filtered, including local
  board drag and pin, rejection after replacement and survival of an
  unrelated edit. This is a native library run with working sources,
  not a test of the published branches.
- `cam1.txt`, Cambium, `cargo test -p cambium --lib graph_canvas` and
  `cargo test -p sprigging --lib`: 23 and 74 passed, respectively.
- `cl1.txt`, Cleromancy, `cargo test --config <callers>/cleromancy-swatch.toml --no-default-features --lib -- ambient`:
  one passed, 158 filtered. The test exercises the actual rounded zoom.
- `k1.txt`, Knot-editor, `cargo test --config <callers>/knot-editor-swatch.toml -p knot-desktop --lib -- composition::recipe::scene`:
  16 passed, 381 filtered. Includes the accepted zoom and the distinct
  behaviour of named controls.
- `r1.txt`, from Retinue's `apps/signalman-desktop`,
  `cargo test --config <callers>/signalman-desktop.toml -p signalman-desktop --test network_face`:
  six passed, two failed, also with one test thread (`r1-serial.txt`).
  Wheel limits passed. The two failures involved pin on press and selection
  at the end of an outside drag.
- `r2.txt`, `r3.txt`, `r4.txt` with diagnostics, `-- --nocapture --test-threads=1`:
  the mark was at (508.10526, 910), 44 by 44, outside the 1100 by 900
  view. Once scrolled in, the captured node was the same one that had
  the semantic target. An outside release sent Down, Move and Up without
  Activate. F31. `r4` passed after the changes.
- `r5.txt`, repeated the original command without tracing, with capture
  and cancellation assertions. Eight passed, including the off-centre
  anchor at both clamps. This is a native host harness, not a window
  capture or device-scale measurement.

### 2026-12-27, publication and branch checks on O-PC

- Graphshell `bed9b4b96` (`gc1.txt`) passed the normal hooks. A concurrent
  documentation change interrupted the first push. A normal retry succeeded
  (`graphshell-published.txt`, `graphshell-pushed.txt`).
- Before publication, resolved the four Zoom hosts against the exact
  local Cambium main commit `cf1a8085` in an isolated offline Cargo home,
  using the declared git source. The normal commit hooks ran. See
  `cambium-land.txt`, `cc1.txt`, `kc1.txt`, `wc3.txt` and `rc1.txt`.
  The first two Woodshed commits stopped on stale nested resolutions,
  first Hocket (`sceno` 0.1.0), then validation/relationship-recipe
  (`curation`). The old per-port locks used Cambium `ac9cf4cc`.
  Renewed the nested resolutions with `cargo update --offline`, including
  Redshank, Ringdown and Knot-document. See `wc1.txt`, `wc2.txt` and
  `nested-*.txt`. The application manifests still follow their branches.
- The five `coordinated-*.txt` push logs show provider push completion at
  02:56:08 and the fourth host at 02:58:06, local time. Read back all
  five main tips. The four host locks each had one Cambium `cf1a8085`
  and one copy of each of the six Scenograph packages at `f4d9e4c`.
  The published git source was fetched using Woodshed's regular Cargo
  home (`published-tree.txt`). These are resolution checks. The host
  tests above ran on the paired sources, not eight full product suites.
- `tw5.txt` excluded despite compiler success: a concurrent Turnstone
  commit hook hid guarded web files. `tw6.txt` repeated the web app
  command without patches at Graphshell `bed9b4b96` and Cambium
  `9a958ff7`, with stable inputs at both ends.
- `tw7.txt` excluded for the same reason on the new Cambium. `tw8.txt`
  compiled and `tn3.txt` and `tn4.txt` each passed 13, but the first
  Turnstone commit check (`tc1.txt`) caught a split git source after
  updating Cambium. Four Graphshell packages were at `2a5dbe5d7`; 36
  at the root and 33 in the web workspace were at `bed9b4b96`.
  Only two documentation files differ between the revisions.
  `cargo update --offline -p mere-cartography` from each workspace
  unified all 40 and 37 respectively. Check every package in a git
  source, not only the application-facing packages.
- `tw9.txt`, from Turnstone's `ports/graphshell/web`,
  `cargo check --offline -j 3 -p graphshell-web --target wasm32-unknown-unknown --features remote-cards-receipt` passed.
  `tn5.txt`, from the Turnstone root,
  `cargo test --offline -j 3 -p graphshell --lib -- canvas_reader::`
  passed 13, 288 filtered. Both used the published git sources without
  patches: Graphshell `2a5dbe5d7`, Cambium `cf1a8085`, Scenograph `f4d9e4c`.
- `w3.txt`, from Woodshed `770799de`, `cargo test --offline -j 3 -p woodshed-views --lib stage::`
  passed 304, 51 filtered, including all four motion tests. Published
  sources, without patches: Graphshell `bed9b4b96`, Cambium `cf1a8085`,
  Scenograph `f4d9e4c`.
- Read back the published branches before removing the alias. Rust sources
  in Turnstone `79185711` and Woodshed `770799de` had six and five lines
  containing `CardMotion`, respectively, and zero containing `PhysicsBoard`.
  Graphshell `2a5dbe5d7` had only the alias. Removed it in `1a0971d99`.
- `board10.txt` without the alias, Graphshell host, repeated `board9`:
  22 passed. `cart5.txt`, `cargo test --offline -j 3 -p mere-cartography --features canvas,physics-engine --lib -- card_layouts arrangement_goldens card_motion board_scene board_camera permitted_actions`:
  37 passed (15 scene, 10 motion, 5 permissions, 3 camera, 3 arrangement,
  1 all-laws). This reruns the recorded layouts, not the old 378 direct
  comparisons. The GPU test remains the earlier separate run.

### Scope of the result, 2026-12-27

Rust source search on the nine related main branches after Graphshell
`1a0971d99` found zero references to the old board name. The four matching
Zoom hosts are not the complete swatch qualification. The engine targets
still distinguish library checks from host evidence:

- Independent packages: single-source checks above and the previous
  independent builds do not by themselves demonstrate old fixture reads
  and incompatible-version refusals for every native and wasm consumer.
- One presentation path: Cartography still lacks MapScene and the D8/D9
  changes. Mere-view still holds a Canvas in `src/view/front.rs` and
  `src/layout.rs` still defines `separate`. The Isocosm world viewer and
  Mesocosm leaf changes remain unverified in their own workspaces.
- Nested content: the earlier tests cover the shared runtime. The real
  hosts still need their slot, refusal, stale input and reflow checks.
- Motion and depth: card replacement, layouts and the earlier test terrain
  are distinct from depth order across Map's direct, seated and GPU paths.
  There is not yet a changed Map for a paired cost run.
- Host parity: the web compiler and native harnesses did not compare
  presented pixels with hit and accessibility bounds. The V8 scales and
  both negative controls still need native and browser runs. Arrow keys
  alone reached 39 of 40 in one scene; with `next_stop` all were reachable.

At 03:17 local the M4 was reachable, Graphshell clean at `ab1e70056`,
one-minute load 2.08, 740 GiB free. It can do the V6 comparison after
the Map work and source sync. T-PC, Y-PC and Q-PC still reported older
Graphshell and Turnstone commits. X-PC had no git on the SSH path.
O-PC ran the checks above. The earlier M4 numbers remain baselines.

## 2026-12-27. World viewer, minimap and fractional leaves

O-PC, `testing/scenograph/2026-12-27-fleet`. These are library and
compiler checks. The nested workspaces keep the parent's target.

- Isocosm `bd71c0b0`: in `mesocosm`, `cargo test --offline -j 3 -p mesocosm-views --lib`
  passed 32 tests (`leaf2.txt`), including marker movement, retained picking
  and replacement. In `cosmograph-host`, `cargo check --offline -j 3 --bin world-graph-viewer --features viewer`
  passed (`world1.txt`). The root all-files gates passed (`ig1.txt`).
- Scenograph `f86e7aa`: `cargo test --offline -j 3 -p scenery --lib` with
  `--all-features` and with `--no-default-features` passed 125 and 104
  respectively (`sc1.txt`). Includes unequal measured radii, flat axes
  and coincident centres. X-PC ran 45 Sceno tests at `e52f981`, then
  at `f86e7aa` checked `scenery --lib --no-default-features` on Linux x86-64,
  wasm32-unknown-unknown and wasm32-wasip2. The normal dependency tree
  excluded scenomise, paint_list_api, Graphshell, Cambium and Genet.
  The two wasm results are builds, not execution of the fixtures.
- Graphshell `8c0d1d0c4`, from `host`: the 11 layout tests in `mv1.txt`
  include the five unchanged hashes. `mv2.txt` is an intermediate run.
  A package-only Cargo refresh split Armillary and Eidetic revisions,
  then Genet, Dramatis and Inker. After `cargo update --offline`, checking
  the entire host resolution found one revision per family repository.
  `cargo test --offline -j 3 -p mere-view --lib --features front-physics,front-images`
  passed 47 tests (`mv3.txt`), including a fixed pointer under zoom,
  pan cancellation, reading the same leaf twice, and saved size, selection,
  placement and camera. Plain (42) and front-canvas (46) also passed (`mv4.txt`).

## 2026-12-27. Paired camera costs, not the MapScene gate

iMac M4, `~/Code/testing/scenograph/2026-12-27-paired`. Graphshell
`1a0971d99` plus `paired-edits.patch` on both sides. The second executable
adds `camera.patch`. Built in the graphshell lane with
`test -j 3 --release -p mere-cartography --features canvas,physics-engine,gpu-nodes --lib`.
Ran the binaries back to back with `CARTOGRAPHY_SCALE_SIZES=10000`,
`--ignored --nocapture frame_cost_by_map_size`. Load averages 4.09,
3.44, 2.88 at both ends. `pair-before.txt`, `pair-camera.txt`. Median ms.
Rest to select are at the whole-map view. Edits are at the near view
left by the scale test. Each edit includes its own frame.

| Path | Rest | Pan | Zoom | Select | Title | Page |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Paint before | 4.089 | 4.053 | 4.071 | 4.490 | 0.651 | 1.094 |
| Paint camera | 3.211 | 3.174 | 3.268 | 4.216 | 0.587 | 1.067 |
| GPU before | 0.465 | 0.649 | 0.598 | 1.325 | 0.318 | 1.330 |
| GPU camera | 0.373 | 1.193 | 0.830 | 1.425 | 0.335 | 1.268 |

One pair does not establish a speedup. Repeat with the completed Map.
With three test threads, then one, 818 passed, 19 ignored and one
fast-forward budget test failed (`camera.log`, `camera-serial.log`).
The same isolated test failed three times on **both** binaries. The
test demanded up to 1,501 simulation ticks from a 360-tick run. On the
M4 it could run out around frame 28 and report a partial or idle step
instead of a budget stop. The fixture now allows a lead tick and all 30 full requests;
the limits and timing assertions are unchanged. With `clock.patch`
the serial suite passed 819, ignored 19 (`clock.log`). Three isolated
repeats passed, two at 30/30 and one at 29/30 within budget.

Scenograph `76e7a9a` exposes the same bodies, keys, links and rider offsets
to a host with a running controller. On O-PC the 16 sceneshifter library
tests with all features passed (`sh2.txt`), including comparison against
the running shifter.

## 2026-12-27. Map scene, reader and pointer

Graphshell `7b1905988` on the iMac M4, same command and folder as the camera
comparison, serial tests. `map1.log`: 819 passed for the first body move.
`map2.log`: 818 passed, the follow test failed (F35). After presenting the
fit before aiming, `map3.log`: 820 passed, 19 ignored. The new two-copy
test uses 84 by 32 and 40 by 60 items, diamond versus square, a pinned
hold and a seeded one. Reorder between press and release keeps the
second copy. Removing the first withdraws its action and cancels its press.
A previous frame is refused. This tests view geometry and input, not pixels.

`pair-map3-before.txt` and `pair-map3-map3.txt`, with load averages
3.09, 3.01, 2.87. At 10,000 pages, medians in ms. The benchmark and
baseline executable are the same ones used above.

| Path | Rest | Pan | Zoom | Select | Title + frame | Page + frame |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Paint before | 3.472 | 3.626 | 3.460 | 8.375 | 0.560 | 1.071 |
| Paint Map | 3.213 | 3.162 | 3.266 | 3.912 | 0.736 | 1.492 |
| GPU before | 0.334 | 0.954 | 0.599 | 1.156 | 0.319 | 1.371 |
| GPU Map | 0.325 | 0.671 | 1.214 | 2.004 | 0.476 | 1.734 |

These numbers precede the stability changes. The layer boundary between
the pooled document and directly painted bodies is still a D5 gap.

## 2026-12-27. Map stability and independent checks

Graphshell `0307afc32`, Scenograph `76e7a9a` (all eight packages in the host
resolution on both hosts). Same folders and M4 test command as above.

- `map4.log` on M4: 819 passed, one old fold assertion wanted byte-identical
  view positions after expansion. D8 requires corridor clearance. The
  persistence byte check still passes. `map5.log` caught a fixture import
  and a declaration ordered after its use. `map6.log` on M4 and
  `map7.log` on M4 / `map7.txt` on O-PC: 822/823 on the Mac and 2/3
  on Windows. The extra all-pairs check included directly linked cards.
  The first hit was with three additions, then with seven after using
  circumscribed clearance for square bodies. Keep the plan's non-linked
  assertion and count the linked contacts separately.
- `map8.txt` on O-PC caught a diagnostic compile error. `map8b.txt`
  passed four focused tests, including collecting commands with and
  without seated content. `map8.log` on the M4: 823 passed, 19 ignored.
  An opt-in test print of command types was removed after the runs.
- At both sizes, two linked pairs overlapped with seven additions
  (less than 36 px on both axes, card width 36). With eight additions,
  5 original pages moved over 1 px after insertion and 10 after opening
  the fold, compared with the starting grid. At 100 and 1,000 this is
  5% / 10% and 0.5% / 1%. All 16 cases passed the displacement limits.
  There were zero non-linked overlaps in the eight-addition crossing
  checks. The grid has chain edges. Its fresh comparison is the stability
  plan's spiral solve followed by 30 relaxation steps. Crossings after
  insertion and opening: 1/2,798 and 2/2,798 at 100; 1/261,735 and
  2/261,735 at 1,000. These ratios describe that fixture only.

M4 `pair-map8-before.txt`, `pair-map8-map8.txt` at 10,000 pages, same
paired edit plus frame command. Load 3.27, 3.54, 3.37. Median ms, before
the final mixed-layer work.

| Path | Rest | Pan | Zoom | Select | Title + frame | Page + frame |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Paint before | 3.189 | 3.676 | 3.539 | 4.159 | 0.568 | 1.045 |
| Paint stability | 3.448 | 4.188 | 3.576 | 4.967 | 0.822 | 4.248 |
| GPU before | 0.352 | 0.545 | 0.493 | 1.033 | 0.322 | 1.307 |
| GPU stability | 0.338 | 1.986 | 1.941 | 1.653 | 0.484 | 4.413 |

## 2026-12-27. Map stacking

Graphshell `d4b79dcae`, same release command on the M4. In the same folder:

- `map9.log`: 823 passed, one failed. Drawing only a prefix on the GPU
  failed the Metal texture readback. `map10.log` and `map11.log`: 822
  passed, two failed. Full-body overlap demoted a card that didn't cover
  the earlier face. The grid row test assumed that any unseated card went
  to the texture. Check every row against which path paints it instead.
- `map12.log` and `map13.log`: 824 passed, one failed. The existing
  texture readback passed. The new move-apart check exposed F42.
  `map14.log`: 825 passed, 19 ignored. This includes tied depth with
  0, 1, 2 and 3 pooled seats, a direct body above a seated face,
  returning to the texture after moving clear and the Metal checks of
  shapes, colours, links, selection and background.
- `map14-device.log` on M4, same wrapper, `test --offline -j 3
  --release -p mere-cartography --features canvas,gpu --test forme_region
  --test physics_device -- --test-threads=1`: 5 and 3 passed. Includes
  device repulsion on the shifter and on Map before and after offload.
  The row flag reader is now compiled only for tests.
- `pair-map14-before.txt`, `pair-map14-map14.txt`. Same 10,000-page
  comparison as above. Median ms, load 3.96, 3.44, 3.92 at the start and
  4.13, 3.48, 3.93 at the end.

| Path | Rest | Pan | Zoom | Select | Title + frame | Page + frame |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Paint before | 3.339 | 3.482 | 3.400 | 4.066 | 0.595 | 1.069 |
| Paint Map | 3.459 | 3.633 | 3.861 | 5.087 | 0.744 | 3.899 |
| GPU before | 0.339 | 0.800 | 0.662 | 1.119 | 0.315 | 1.238 |
| GPU Map | 0.330 | 0.583 | 1.842 | 1.785 | 0.528 | 4.187 |

The texture and command tests are offscreen. Device-scale comparisons
of actual native and browser hosts and their broken controls remain open.

### Scope check after Map

- Independent packages: X-PC ran the 45 sceno tests and checked
  `scenery --no-default-features` on Linux and both Wasm targets.
  Builds don't exercise every consumer's old and incompatible fixtures.
- Presentation: Map, Mere-view, the world viewer and minimap now have
  the changes missing at the prior check. The graph boundary still leaks
  into frame helpers and page-keyed pooled seats. The two-copy test
  doesn't establish late measurement or saved-map behavior.
- Nesting: the mixed layer test uses the pooled document. Both live
  directions of nesting, measurement, refusal, revoked capture and
  stale delivery across the actual hosts remain to be checked.
- Motion and depth: all three arrangement tests, Metal readback, the
  mixed stack, motion tests and the paired timing run passed. The
  earlier terrain gate is separate. The focus controller tests don't
  establish host gestures or restore through the complete application.
- Hosts: the caller runs in this record do not cover every swatch route
  or the four device scales and two negative controls on each host.
  In the earlier keyboard check arrows alone reached 39 of 40 in one
  scene. Arrows with `next_stop` reached all.

A six-line repeat check over the changed Rust paths and shared view
implementation found and removed the extra Map candidate selector
(F39). The GPU now consumes the displayed order instead of sorting by
yaw again. Three remaining matches, in Turnstone's projection commands
and Woodshed's relationship views, occur twice each before `79185711`
and `770799de` respectively. This is a check for repeated code, not
a claim that the migration shrinks the codebase.

### 2026-12-27. Mounted input and fractional leaves

O-PC, `testing/scenograph/2026-12-27-hosts`. At `077eda2` both
`native.log` and `wasm32-wasip1.log` passed 633 tests: 9 curation,
125 scenery, 16 sceneshifter, 45 sceno, 0 backdrops, 114 scenograph,
273 scenomise and 51 scenotime. Workspace libraries with scenery/spatial,
the Wasm executable run by Node with scripts/wasi-run.mjs. This includes
old-format reads and version refusals. These are not browser runs.
With F45 and F46, `sc3-native.log` and `sc3-wasm32-wasip1.log` each
passed 126 scenery tests with spatial enabled. Checked the slop before
a pan, restored velocity, and the previous specimen formula including
single, horizontal, vertical and large-offset point sets.

M4, same paired directory: hosts1 failed a pre-frame pick at an invisible
corner. Square marks with rounding must use the rounded outline even in
the initial unpainted view. hosts2 passed 824, 19 ignored, after the
correction and a post-paint check. Includes the two-copy pool, delayed
keyboard move, reordered roots, new homes and lost-root tests. It precedes
the command and shared pointer changes.

### 2026-12-27. Map input, focus and crowded zoom

O-PC, same hosts directory. `cart1.log` failed at the route endpoint
adapter; `cart2.log` and `cart3.log` passed 24 and 39 focused tests.
M4, `~/Code/testing/scenograph/2026-12-27-paired`: hosts3 failed the
withdrawn-action test. A refused move must still allow selecting the
pressed item on release. After the correction hosts4 passed 825, 19
ignored. hosts4-device passed five Forme region and three physics
device tests. These are offscreen device tests.

M4 release, 10,000 pages, same test as above. Files
`pair-hosts4-before.txt` and `pair-hosts4-after.txt` use the retained
baseline and the candidate in succession. Median milliseconds, each
edit including its own frame:

| Path | Rest | Pan | Zoom | Select | Title | Page |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Paint before | 3.743 | 3.817 | 3.825 | 10.804 | 0.785 | 1.411 |
| Paint after | 3.737 | 4.285 | 4.244 | 5.839 | 0.741 | 3.888 |
| GPU before | 0.344 | 0.639 | 0.568 | 1.336 | 0.324 | 1.579 |
| GPU after | 0.407 | 0.961 | 0.796 | 1.879 | 0.753 | 5.084 |

The whole map fits. In the crowded view GPU zoom took 9.620 ms at
4,264 icons, including 8.76 ms in the faces phase. The earlier
`pair-map14-map14.txt` also missed at 8.946 ms. This corrects the scope
of the earlier pass. Repeat both detail modes on the combined code.

### 2026-12-27. Combined detail and mounted input

M4, same directory. Combined `e8ac3d928` with `49c11e54e`. The face
renderer borrows the address of the occurrence's page. `combined1.log`
passed 830, 20 ignored. `combined1-device.log` passed 5 Forme region and
3 physics tests. The two ignored release tables ran separately, one
thread at a time, with `CARTOGRAPHY_SCALE_SIZES=10000`. Files
`pair-combined1-{before,after,adaptive}.txt` retain uptime, the prior
binary, standard detail and adaptive detail in succession. The following
are the **largest** reported medians among whole, busy and near, in
milliseconds. Title and page include the edit and its own frame.

| Detail and path | Rest | Pan | Zoom | Select | Title | Page |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Standard paint | 1.768 | 1.906 | 2.359 | 3.352 | 0.636 | 3.903 |
| Standard GPU | 1.589 | 2.114 | 2.059 | 3.508 | 0.585 | 4.519 |
| Adaptive paint | 1.085 | 1.550 | 1.533 | 2.140 | 0.643 | 3.528 |
| Adaptive GPU | 0.436 | 1.866 | 1.856 | 1.522 | 0.602 | 4.374 |

Specifically, the crowded GPU zoom with 4,264 visible took 1.713 ms
standard and 0.465 ms adaptive. Both detail modes pass the 8 and 16 ms
limits here. This is the Map frame test, not end-to-end host latency.

### 2026-12-27. GPU upload and host readbacks

Graphshell `4d4136958` is the merge above. `e7f4b50e0` also sources the
plain GPU body from the mounted solid and the location from Map's
position source. M4 `combined2.log` passed 831 tests, 20 ignored.
`combined2-device.log` passed five region and three physics tests.
The same two release tables ran separately after this change
(`pair-combined2-{before,after,adaptive}.txt`). Largest medians as above:

| Detail and path | Rest | Pan | Zoom | Select | Title | Page |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Standard paint | 1.648 | 1.637 | 1.715 | 2.508 | 0.706 | 4.146 |
| Standard GPU | 1.611 | 2.021 | 2.261 | 3.541 | 0.555 | 4.544 |
| Adaptive paint | 1.060 | 1.558 | 1.543 | 2.154 | 0.645 | 3.742 |
| Adaptive GPU | 0.430 | 2.003 | 1.521 | 1.984 | 0.541 | 4.267 |

Verified the tested tree against the published commit before updating
the M4 checkout. O-PC `gl1.log` and `gl2.log` include hooks and pushes.

O-PC, `testing/scenograph/2026-12-27-hosts`. Turnstone's native
`tn1.log` passed 20 reader and command tests with the paired Cartography
checkout. The first device run needed the renderer's tile cache (tn2).
The next read local AccessKit bounds without the parent transforms (tn3).
The corrected run (tn4, tn4-bounds) used the absolute placement and
the native root scale. The browser needed the published focus API and
the host tree trait (web1 to web4). The first mirror lookup missed the
swatch button's text name (browser1). Browser2 used the button too.

Each of tn4 and browser2 compared all 12 combinations of Map, remote
board and swatch at device scales 0.75, 1, 1.5 and 2. Each comparison
also rejected the previous frame and the three-pixel shift. The swatch
paints a ten-unit glyph inside a 44-unit target. Tests compare the paint
and hit extents separately. These are Windows GPU texture readbacks and
headless Chrome compositor captures against the web mirror, not a test
with a physical assistive device. The earlier checkpoints precede the
final dependency refresh.

### 2026-12-27. Published dependencies and negative controls

O-PC, same hosts directory. Paired the Turnstone worktree with Graphshell
`e7f4b50e0` and Scenograph `3d74c32`. `tn6.log` and `tn6-bounds.log`
passed all twelve native comparisons; `web5.log` and `browser5.log`
passed all twelve in Chrome. For every row both the displaced and
earlier-frame target failed the same comparator. Readbacks and target
records are under `tn6/` and `browser5/`. At 1x the web test also sent
pointer events to select the page, open View controls, enter focus, leave
focus and confirm the command changed back. It activated the swatch's
node too. See `browser5/focused.png`. The previous `browser3` reached
the same input checks but timed out exiting Chrome.

`tn5.log` ran the portable host library: 294 passed, 8 ignored, 1 failed.
The passing cases cover the reader, saved scenes, edited projections,
offers, motion and command availability. In
`local_intake::tests::intake_ingest_preserves_existing_layout_and_physics_while_selecting_new_member`,
adding an unrelated address moved an existing page at (23, 11) to
(−21.297373, 11). This is a separate check from clearing linked pairs.

Cambium's `v7a-cambium.log` passed 23 swatch tests and
`v7a-cleromancy.log` passed the ambient rounded-wheel anchor. Mesocosm's
first diagram attempt borrowed the coordinate list while trying to
consume it. Iterating by reference fixed that. The binary filter in
`v7b-isocosm.log` matched zero tests. `v7c-isocosm.log` used the library:
the independent body map and seven other founding tests passed. Three
additional simulation assertions failed: relevant flows in the generated
population, offsite population change and the original at the displayed
tick after comparing edits. `v7c-views.log` passed all 33 view tests.
Isocosm `43dee302`: `ig1.log` is the all-files gate and `ic1.log`
is the two-file commit, normal hooks and publication.

### 2026-12-27. Caller sweep and Turnstone integration

O-PC, same hosts directory. Each tested workspace resolved its moved
packages at one Scenograph revision, `3d74c32`. The eight repositories
in F29 now have these focused checks on published dependencies:

| Caller | Check | Result |
| --- | --- | --- |
| Cambium | v7a-cambium, swatches | 23 passed |
| Cleromancy | v7a-cleromancy, rounded wheel | 1 passed |
| Graphshell | gv1, Mere-view with physics and images; gv1-board, board tests | 47 and 22 passed |
| Isocosm | v7c-views and v7c-isocosm, above | 33 and 8 passed, 3 simulation failures |
| Knot-editor | v7a-knot-editor, recipe scene | 16 passed |
| Retinue | v7a-retinue, Signalman desktop network face | 8 passed |
| Turnstone | tn12, canvas reader and viewer commands | 20 passed, 1 ignored and run separately in tn11 |
| Woodshed | v7a-woodshed, Stage | 304 passed |

This tests the view paths, not the entire application suites. The
identity check used the actual child workspaces, including Signalman
desktop rather than the Retinue root. The four-repository six-line
check over the changed Rust files (`window-check.py`) found no new
repeated block outside the excluded test and scale fixture paths. It
cannot detect the same algorithm written differently.

Turnstone `9b3dd727` combined with `9a6dcec7` in `d6d6afd1`. The
first two hook runs (`tc1`, `tc2`) caught multiple Cambium and Genet
revisions. The third passed. The first merge check (`tmerge`) found
the native lock predated the new Map detail setting. Renewed Pandect
and aligned Seiche with the browser. Final native and web workspaces:
Graphshell `e7f4b50e0`, Mere `9f85453f`, Cambium `ce7d53af`, Genet
`6fb78426`, Seiche `750ecc62`. The tracked manifests still follow main.

`web6.log` and `browser6.log` passed on the merged tree, as did
`tn11.log` and `tn11-bounds.log`. All 24 comparisons rejected the
previous frame and a target shifted right by three physical pixels.
`browser6/focused.png` shows Leave focus beside Fit selection with
the adaptive controls. The merge and push checks passed (`tmerge2`,
`tland`). After refreshing Cartography in the primary checkout, the
20 reader and command tests passed there too (`tmain.log`).

`intake-main.log` reproduced F49 on parent `9a6dcec7` with its unchanged
lock (Graphshell `49c11e54e`). The same assertion failed with the same
coordinates on the merged tree before and after the native refresh
(`tn7.log`, `tn10.log`, 294 passed, 1 failed, 8 ignored each). Three
older test executables on O-PC still pass that assertion. The failure
predates the focus controls and remains open. It is not the linked-pair
clearance question.

## 2026-12-28. Intake, saved faces, nested content and the engine

O-PC evidence below is in `Code/testing/scenograph/2026-12-27-hosts`.
M4 evidence is in `~/Code/testing/scenograph/2026-12-27-paired`. D13,
D14 and D15 resolve F49, F50 and the question in F38 respectively.

### Contracts, motion and depth

At Scenograph `e6515d1` plus document edits,
`cargo test --offline -j 3 --workspace --lib --features scenery/spatial`
passed 634 tests on Windows and the same 634 with
`--target wasm32-wasip1` and the Node runner (`sc4-native.log`,
`sc4-node.log`). In crate order: 9 curation, 126 scenery, 16
sceneshifter, 45 sceno, 0 backdrops, 114 scenograph, 273 scenomise,
51 scenotime. These include fold migration and bad versions, occurrence
precedence, repeated sources and late input, the recorded gesture script,
supplied Seiche keys in different insertion orders, rebind and removal
of sampled bodies, held and authored positions, lift against elevation,
tilted picks and hill occlusion. The hill is the D3 test field.
Arrow-only traversal on the earlier 40-item fixture reached 39; reading
order with `next_stop` reaches every item.

`independent4.log`: separate `--lib --no-default-features` checks of
sceno, mere-curation, scenograph, scenomise and scenery. Their normal
dependency trees excluded both hosts and the paint API. Scenery passed
105 tests without defaults and 121 with only paint and spatial enabled.
Its no-default library also checked for wasm32-unknown-unknown,
wasm32-wasip2 and x86_64-unknown-linux-gnu (`independent4-targets.log`).
These last three are compilation checks.

### Map on M4

The six Cartography file hashes matched O-PC. Release library
`--features canvas,physics-engine,gpu-nodes`, one test thread:
833 passed, 20 ignored (`faces1.log`). Includes paused grabs, both
arrangement golden fixtures, the mixed and unrelated arrival tests,
the 100 and 1,000 page checks, fold expansion and reversible focus.
`faces1-device.log`: 5 region tests and 3 Metal physics tests passed.
On O-PC `arrival1.log` passed the six Map scene tests. No change to
the directly linked clearance exemption.

`canvas::tests::scale::frame_cost_by_map_size`, 10,000 pages.
Largest median in ms across the two paths and all applicable windows,
including the busy window. The last two columns include the edit frame.
The retained baseline and both detail modes ran consecutively
(`pair-faces1-{before,after,adaptive}.txt`). These are frame preparation
measurements, not end-to-end latency.

| Build | Rest | Pan | Zoom | Select | Title | Page |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Earlier baseline | 3.517 | 3.772 | 5.441 | 4.522 | 0.588 | 1.470 |
| Standard | 2.191 | 2.047 | 2.132 | 3.149 | 0.661 | 5.135 |
| Adaptive | 1.266 | 1.927 | 1.869 | 2.826 | 0.774 | 5.309 |

### Leaf resources and a live document

Cambium `ae30be71`: `leaf4.log`, 31 Cambium, 44 Rootstock and
7 Sprigging focused tests. The image controls cover malformed RGBA,
two local keys spliced into one frame, repeated captures, replacement,
native and portable translation. `leaf1.log` had a test type error.
`leaf3.log` assumed an image was the whole splice, but the leaf has
surrounding clips. The test now checks the exact image count and keys.
`leaf2.log` and `leaf5.log` used Genet `e249984d` and `215e5bfb`.
On the latter, 836 Cambium and 74 Sprigging tests passed. Rootstock
passed 464, ignored 19 and failed the same three tests at
`semantics/text/measure/tests.rs:171`: a 20 px selection box versus
a 16 px monospace shape. Those text checks failed on this revision.

Graphshell `host`, Mere-view with `front-physics,front-images` and
`--include-ignored` passed 51 tests (`faces7.log`), including replacement
of the face provider during a pan. Bare overrides an embedded sprite,
missing artwork stays bare, and the host can withdraw and restore its
favicon and custom pixels without changing the saved scene.
`nested7/nested-{assigned,scrolled,measured,withdrawn}.png` are Windows
Genet/Netrender device readbacks. A saved scene painted by Mere-view
occupies a Genet custom leaf in a scenery slot. At 610 by 190 the outer
card clips the lower face. A 30 px document scroll moves the painted
favicon without changing the inner camera. The inner camera then zooms.
Genet reflows to a measured 590 by 460 and the lower face becomes
visible. The test routes keyboard and pointer events, loses capture,
withdraws the slot, checks the next frame for stale pixels, refuses
input and rejects old measurements before and after remount.

Earlier attempts: `faces1.log` caught a module path, `faces2.log` ran
49 tests against the local Cambium checkout. `nested3` caught the card
border matching a broad red threshold. The test checks exact source
colours and the outside pixels. `nested4` exposed the full panel's
header allowance; a standalone leaf uses the existing canvas-only mode.
`faces5.log` expected a cancellation even after withdrawal. The final
test distinguishes live cancellation from the stricter refusal (F51).
`faces6.log` passed the isolated device test on the published Cambium
dependency before the provider-change test was added.

Graphshell `88f2619f2` passed its normal commit and push checks.
The six Cartography files in the M4 runs matched the published blobs
before the fast-forward. Turnstone's root and browser workspaces
both resolved that revision, Cambium `ae30be713`, Genet `215e5bfb6`,
and Scenograph `e6515d196` (`tres3.log` dry run, `tres4.log` applied).

### Host controls

O-PC `tn13.log`: a saved-scene address at the origin covered the
asserted target. Moved the authored target and adjusted the camera
to keep the same device position. `tn14.log` treated revocation as
cancellation; the two controls now check their different outcomes
(F51). `tn15.log` and `tn15-bounds.log` passed on the prior resolution.

`browser7.log` and `browser9.log`: a board click selected the card
but the arrow did not reach it. The probe also caught the old
measurement injecting pointer events during touch (F52 and F53).
`browser8` and `browser10`: Enter on a focused page enters Document
scope. The editor is in Panes → Document tools → Open details. The
projection editor and scene controls are in Inspector. Practice
requires its dataset and workspace attribute. The longer composition
script was still running at the old timeout, not a passing result.
`browser11` verified the reopened metadata, camera restore after pan,
projection and practice routes. The edit itself was still running at
60 seconds, so the runner now waits for the scenario's terminal result.

### Published dependency checks, O-PC

Turnstone `98562597` passed the normal commit and push hooks, including
both Clippy runs and convergence in four workspaces (`tpub1.log`).

- Graphshell `88f2619f2`: `board5.log`, 22 host board tests;
  `map5.log`, 24 Cartography tests covering scene placement, motion,
  permissions and unchanged arrangement goldens. `bare5.log`, 49
  Mere-view tests on `front-canvas` alone. The one ignored device test
  ran with physics and image decode in `faces7.log`.
- Turnstone `tn16.log`: `cargo test --offline -j 3 -p graphshell --lib
  -- --test-threads=3`, 295 passed, 8 ignored. The unchanged
  `intake_ingest_preserves_existing_layout_and_physics_while_selecting_new_member`
  passed. The `x = 23` check that caught F49 is still present.
- `tn17.log`: explicitly ran the ignored native scale test. The app
  saved a view, edited a member, changed and restored the camera and
  checked the edited name. A mounted board offer reached the reader.
  Touch selected a card, a drag changed its position, cancellation
  restored it, permission withdrawal kept the last allowed position
  and the next drag was refused. Keyboard traversal moved focus.
- `web12.log`, `browser12.log`: rebuilt the browser workspace with
  `remote-cards-receipt` and ran the board in Chrome. `browser13.log`
  reran all surfaces with stricter coordinate and focus checks and
  `--product`. In `browser13/board-input.json` a press selected 5.
  Right focused 6 without moving the selection. Touch changed both
  x intervals from [240,360) to [264,384); cancellation restored
  both. The offer at revision 2 changed 0005 to A005, preserving
  focus, selection and bounds. Chrome also exercised the swatch and
  Map's Focus neighbors and Leave focus (`browser13/focused.png`).
- In the same temporary Chrome profile the application scenario
  runner saved the title and tags, reopened the saved graph on a new
  page, saved a scene, panned, verified that the camera differed,
  and restored its camera and geometry. Inspector loaded a projection
  with three occurrences. The practice workspace switched to Compare
  and back to Relations. All five scenario results were `ok`, including
  `browser13/saved_edit.json`. These are application scenarios, not
  CDP-generated keystrokes in each form field.
- `tn17-bounds.log` and `browser13.log`: Map, remote board and swatch
  at 0.75, 1, 1.5 and 2, Windows Genet device readback and headless
  Chrome WebGL2 with SwiftShader. 24 comparisons passed. The largest
  gap between pick and accessibility edges on either host was 0.5
  physical px. All 24 prior frames had the same picks and failed by
  frame number. All 24 shifts of 3 physical px failed. This measures
  host rendering and the accessibility trees, not a physical display,
  screen reader or touch device.

### Identity and ownership

`id5.log` and `id6.log`: 14 lockfiles including both Turnstone workspaces,
Graphshell host, Mesocosm and Signalman desktop. One identity per
moved package in each workspace using it. Different independent
workspaces still resolve different commits. The Retinue and Mere
roots do not resolve any of the eight packages.

`window5.log` and the published comparison `window6.log` checked
this change against Cambium `ce7d53af`,
Graphshell `2e471aa16` and Turnstone `d6d6afd1`: zero new repeated
six-line windows outside tests and scale fixtures. The semantic
check matters too. Cartography uses its existing icon and inset
code and Genet's image lookup. Sprigging carries resources through
the leaf frame, not a second image cache. Mere-view delegates standard
marks to scenery. The board uses the graph's existing focus request,
the shown view for picks and scenery for gestures. The scenarios use
the existing runner, saved graph and practice data.

### Concurrent change to the version boundary

Scenograph `eb07976` landed while Turnstone was in its hooks. Graphshell
long-runs D88, B-G3 supersedes the fold migration check above. Repeated
the workspace library run with spatial enabled: 634 Windows and 634 Node
WASI tests passed (`sc5-native.log`, `sc6-node.log`), including
`a_saved_version_one_record_is_refused_by_name` on both. The version 1
fold now fails as “a fold record before stand-ins”. The supported dataset
fixtures still read. `sc5-node.log` failed to find the runner relative
to the curation crate. The successful rerun used the absolute path to
`scripts/wasi-run.mjs`. The host runs above resolved `e6515d196`; they
do not attest to the later fold-format change in application storage.

### 2026-12-28. Rootstock follow-up

Cambium `a8b61887`, a descendant of `ae30be71`, switched editable
text in `owned_layout/text_measure.rs` to selection clusters. On O-PC
`leaf6.log`, the same three library suites passed: 836 Cambium, 467
Rootstock (19 ignored) and 74 Sprigging. This resolves all three text
failures in `leaf5.log`. The Turnstone comparisons above were on the
earlier Cambium revision.
