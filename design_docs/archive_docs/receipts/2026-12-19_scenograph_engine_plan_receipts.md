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
