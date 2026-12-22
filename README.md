# Scenograph

Scenograph is a scene layout and presentation engine in Rust. It turns authored
recipes and disclosed data into placed scenes, and updates, picks and replays
them. It is a peer of [Genet](https://github.com/merely-made/genet): Genet lays
out documents, Scenograph lays out scenes, and a host can put either inside the
other.

| Crate | Role |
| --- | --- |
| [`sceno`](crates/sceno/) | Scene vocabulary: source references, spaces, footprints, persisted scores, scene instances |
| [`scenotime`](crates/scenotime/) | Scene runtime: epochs, idempotent diffs, host-clocked transitions, picking, traces |
| [`sceno-backdrops`](crates/sceno-backdrops/) | Metre, fretboard, terrain and templated-sequence scenes from disclosed data |
| [`mere-curation`](crates/curation/), library `curation` | View-local subgraph specifications and versioned fold records |
| [`scenograph`](crates/scenograph/) | Authoring model: definitions, readings, classes, marks and presentation rules |
| [`scenomise`](crates/scenomise/) | Validation, compilation, the solver registry, arrangements and relation routing |
| [`scenery`](crates/scenery/) | The shared view. Name held, no API yet |
| [`sceneshifter`](crates/sceneshifter/) | The optional Seiche motion adapter. Name held, no API yet |

The [scene guide](crates/README.md) covers the vocabulary and the compile
pipeline. The [design index](design_docs/DOC_README.md) holds the architecture.

## Using it

```toml
[dependencies]
sceno = { git = "https://github.com/merely-made/scenograph.git", branch = "main" }
scenomise = { git = "https://github.com/merely-made/scenograph.git", branch = "main" }
```

Take every scene crate in one build from the same source. Two copies with equal
names and versions are different Rust types.

`scenograph/editor` and `scenomise/authoring` use `backstep` and `workbench`
from [Cambium](https://github.com/merely-made/cambium). Neither feature is on by
default, and the crates otherwise build without Cambium.

## Local checks

```sh
cargo test --workspace --all-features
cargo check --workspace --target wasm32-unknown-unknown
```

The family tracks Git branches. Locks are local; `house resolved show <commit>`
reads the resolution recorded in Git notes.
