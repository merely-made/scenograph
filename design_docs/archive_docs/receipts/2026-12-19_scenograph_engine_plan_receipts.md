# Scenograph engine plan receipts

Evidence for the [engine plan](../../scenograph_docs/implementation_strategy/2026-12-19_scenograph_engine_plan.md).
Raw logs, locks, commit maps and the scripts are kept on the machine that ran
them (O-PC) under `Code/testing/scenograph/`. Windows x86-64, Cargo 1.100.0,
stable.

## 2026-12-21: export

- Sources: Graphshell `dce5fff4` and Cambium `3781ce80`, each filtered with
  `git filter-repo` to the current and former paths of the crates it keeps.
  Under D5 `scenograph` and `scenomise` come from Cambium and the other six
  crates, with the documents, from Graphshell. Each commit is held once.
- Filtered history: 347 and 139 commits. `git fsck` passed.
- Compared path, mode and blob for every selected file against the donors
  before any layout edit: 63 of 63 and 119 of 119 equal.
- After the move to `crates/<name>`: 182 of 182 donor files present. Changed
  files were four crate READMEs, `crates/README.md`, three documents and
  `crates/scenomise/Cargo.toml`.
- Join `1a869e8`; workspace, policy and notices `e1f2a0f`.
- The history from before 2026-11-11 stays in Mere and is cited by path.

## 2026-12-21: the workspace alone

Run at `e1f2a0f`, sources from GitHub, no sibling path in any manifest.

- `cargo test --workspace --all-features`: 553 passed, 0 failed, 24 suites.
  The donors passed 128 (Graphshell's four crates) and 425 (Cambium's two)
  on the same day, 553 together, with the old persisted fixtures included.
- `cargo check --workspace` passed for `wasm32-unknown-unknown` (default and
  all features) and `wasm32-wasip2`.
- Every pre-commit hook passed.

## 2026-12-21: rehearsal of the order

Local clones of every repository, with the real dependency URLs resolved from
a separate Cargo home, `cargo generate-lockfile --offline` from no lock. This
proves which sources a graph holds. It does not compile anything and does not
test an empty registry cache. 39 roots, grouped by name and version with
their sources compared.

| State | Roots with two copies or a failed resolve |
| --- | --- |
| Before | 0 |
| Consumers switched, donors unchanged | 7 at first, 0 with the overlap in those seven too |
| Cambium's copies retired | 0 |
| Graphshell's copies retired | 0 |
| Overlap patches removed | 0, every moved crate from `scenograph.git` only |
| Control: donors retired, consumers not switched | 9 of 9 roots tried failed |

The table skipped one state: Graphshell's preparation published, consumers not
yet switched. That state holds two copies in any consumer that builds the
Graphshell host. See the live cut below.

## 2026-12-21: the live cut

Times are local (UTC-5).

- 16:42: Graphshell `08ee7f43` prepared the host. Its patches apply only when
  Graphshell is the root, so an unswitched consumer then compiled `sceno` from
  both repositories. merelyllc.com deployed twice in that window (runs
  `50902805433` and `50905005088`) and both failed with E0308 in
  `mere-cartography`. The switch should have reached the consumers first, or
  in the same minute. Other consumers were exposed until their own push.
- 17:09 to 17:15: consumers switched with the overlap. Turnstone `2b2d5872`,
  merelyllc.com `963d7a8`, Cleromancy `dad2a9f`, Isocosm `55a18ef2`, Woodshed
  `afc7983a`, Knot `c9e8f01`, Retinue `04cc6ba82e3`, Distillery `c94364d`,
  Dramatis `cb2f714`.
- Cambium `6f814a7d` and Graphshell `7a5ecde0` (17:29) retired their copies.
- Overlap patches removed: Dramatis `fe3ffae`, Retinue `637054d5b61`,
  Cambium `ac9cf4cc`, Woodshed `df6e0b72`, Turnstone `c451f6b0`, Isocosm
  `efd761cd`, Distillery `6ac569b`, merelyllc.com `c7ac149`, Cleromancy
  `9c1d1e5`, Knot `8ce3276`.
- The first site deploy after the switch (run `50911035532`) succeeded and
  carried the two changes that had failed to deploy.

Checks on the way, all on O-PC:

| Check | Result |
| --- | --- |
| Commit hooks (clippy on all targets, convergence, `house patches`) in every repository | passed |
| Graphshell contract root, all features | 337 passed |
| Graphshell host: `incipit`, `mere-cartography`, `mere-view` | 857 passed |
| Cambium workspace | 1,759 passed, 3 failed |
| merelyllc.com, all targets | 113 passed |
| Dramatis workspace | 952 passed, 1 doctest failed |

The four failures also fail on the commits before the move (Cambium
`3781ce80`, Dramatis `2873f22`): two in `pelt-core`'s `workspace_retirement`,
one in `tabard-workshop`'s `release_host_acceptance`, and a `gaz` doctest that
needs the `jscontact` feature.

## 2026-12-21: published state

- Fresh online locks: each repository's published `main` checked out, no
  lock, `cargo generate-lockfile` against GitHub and crates.io. 39 of 39
  roots resolved. 177 lock entries for the moved crates, all from
  `scenograph.git` at `f9616ae6`; no name and version came from two sources
  in any lock.
- A fresh clone of this repository at `f9616ae6`, against the retired
  Cambium: `cargo test --workspace --all-features`, 553 passed, 0 failed.
- `cargo check` for wasm passed: Cambium with `cambium-web`, Turnstone's
  Graphshell companion, Redshank's and Woodshed's web apps, merelyllc.com's
  `repo-graph` (`wasm32-unknown-unknown`), and Graphshell's block and viewer
  guests (`wasm32-wasip2`).
- Not run: headed or visual checks of the consumers, and Linux, macOS or
  Android builds.

### Consumers' own tests

Run on O-PC (Windows) after the switch. Where a test failed, the same test
ran at that repository's last commit before the switch with the lock
recorded for it in `refs/notes/resolved`.

| Repository | After the switch | Before the switch (`commit`) |
|---|---|---|
| Distillery | 320 passed | not needed |
| Retinue `signalman`, `station-route` | 86 passed | not needed |
| Signalman desktop | 93 passed, 5 failed | the same 5 fail (`e139f2d11a2`) |
| Knot | 827 passed, 6 failed | the same 6 fail (`0e73b41`) |
| Woodshed | 1,986 passed, 9 failed | the same 9 fail (`3de50c14`) |
| Isocosm | 740 passed, 1 failed | not run; `isocosm-views` is unchanged by the switch |
| Turnstone `graphshell`, `turnstone` | 2,005 passed, 2 failed | 2,005 passed, the same 2 fail (`2c2b7ced`) |
| Cleromancy | 337 passed | not needed |

- The Isocosm failure (`the_palette_carries_the_stylesheets_colours`) comes
  from Isocosm `2ea1badf`: it removed the `@tile-kinds` comment inside the
  stylesheet string that `board_css` replaces with the generated tile
  colours, so those rules are missing from the app's stylesheet as well.
- Two Knot failures and Turnstone's `capture_conflict_fixture` compare
  LF output with a fixture checked out as CRLF.
- Retinue's workspace does not build as one unit on a desktop
  (`embassy-time-driver` takes two tick rates), so its scene consumers were
  tested by package.

## 2026-12-21: release to crates.io

Published from `418dd70` in this order, each confirmed on crates.io before the
next: `sceno` 0.1.1, `scenotime` 0.2.0, `sceno-backdrops` 0.1.1,
`mere-curation` 0.1.2, `scenograph` 0.1.1, `scenomise` 0.1.1, `scenery` 0.0.2,
`sceneshifter` 0.0.2. Every page's repository link is this repository. Logs are
in `Code/testing/scenograph/release/` on O-PC.

- `mere-curation` 0.1.1 and `crates/curation`: no difference outside comments
  and line endings.
- No manifest in the family requires `scenotime` with a caret or an exact 0.1.
- Before the push: this workspace with all features, 553 passed, 0 failed.
  Graphshell's host against the renamed package (`incipit`, `mere-cartography`,
  `mere-view`), 857 passed, 0 failed, as before.
- The same three packages with all features: `mere-cartography`'s
  `fast_forward_on_the_canvas_stops_at_the_budget_and_reports_the_speed`
  failed once while other builds held the CPU (one frame took 5.4 ms against a
  bound of 4.9 ms). It passed twice alone and in the default run above.
  `mere-view` did not run with all features.
- `cargo publish --workspace --dry-run --all-features` built all eight packages
  before any was live. With a version on `script-didge` it stopped at
  `scenograph`.
- Graphshell `c733f09a` followed `418dd70` in one step.
- Fresh online locks after both pushes: Graphshell's host, Turnstone, Knot, Woodshed,
  Cambium and merelyllc.com resolved, with each scene crate from `scenograph.git` only.
- A scratch project depending only on the eight published crates, with their
  features on, resolved with no Git source and passed `cargo check`.
