# Scenograph

Scenograph is an experimental scene layout, compilation, and presentation
engine in Rust. It turns authored recipes and disclosed data into placed
scenes, then updates, picks, and replays them alongside
[Genet](https://github.com/merely-made/genet) (Genet lays out documents,
Scenograph lays out scenes, and a host can nest either inside the other).

## Workspace

| Crate | Path | Role |
| --- | --- | --- |
| `sceno` | [`crates/sceno/`](crates/sceno/) | Scene vocabulary: source references, spaces, footprints, persisted scores, scene instances |
| `scenotime` | [`crates/scenotime/`](crates/scenotime/) | Scene runtime: epochs, idempotent diffs, host-clocked transitions, picking, traces |
| `sceno-backdrops` | [`crates/sceno-backdrops/`](crates/sceno-backdrops/) | Metre, fretboard, terrain, and templated-sequence scenes from disclosed data |
| `mere-curation` (`curation`) | [`crates/curation/`](crates/curation/) | View-local subgraph specifications and versioned fold records |
| `scenograph` | [`crates/scenograph/`](crates/scenograph/) | Authoring model: definitions, readings, classes, marks, and presentation rules |
| `scenomise` | [`crates/scenomise/`](crates/scenomise/) | Validation, compilation, solver registry, arrangements, and relation routing |
| `scenery`, `sceneshifter` | [`crates/scenery/`](crates/scenery/), [`crates/sceneshifter/`](crates/sceneshifter/) | Reserved packages for the shared view and optional Seiche motion adapter |

See the [scene guide](crates/README.md) and
[`design_docs/DOC_README.md`](design_docs/DOC_README.md).

## Using and building

Take every scene crate in one build graph from the same git source on `main` so
shared types unify (`scenograph/editor` and `scenomise/authoring` optionally
pull `backstep` and `workbench` from [Cambium](https://github.com/merely-made/cambium)):

```toml
[dependencies]
sceno = { git = "https://github.com/merely-made/scenograph.git", branch = "main" }
scenomise = { git = "https://github.com/merely-made/scenograph.git", branch = "main" }
```

```sh
cargo test --workspace --all-features
cargo check --workspace --target wasm32-unknown-unknown
```

Enable commit hooks with `prek install` and run `prek run --all-files`.
`Cargo.lock` is untracked; inspect recorded resolutions via
`house resolved show <commit>`.

## License

MPL-2.0 ([`LICENSE`](LICENSE)).

---

*This readme is periodically refreshed with an automated workflow. I edit as needed but take it with a grain of salt!*
