# sceneshifter

The optional motion adapter of the Scenograph scene engine. It binds the
instances of a placed scene to Seiche bodies, so that one view can run with
simulated motion or without it.

A `Shifter` reads a scene and gives every visible item, and every fold shown as
a summary, a body whose home is its solved position. A
[`scenery`](https://crates.io/crates/scenery) view takes the shifter as its
`motion`. The scene is never written to, so a view that stops reading the
shifter shows the solved positions again under the same ids.

| Module | Holds |
| --- | --- |
| `bodies` | which body stands for which item or fold, its Seiche key, and the links between bodies |
| `roles` | seeded, anchored and pinned bodies, by item, by the scene's holds, by group or by default |
| `sampler` | positions for a view, and samples that are refused once the scene is bound again or loses an item |
| `drag` | one body moved by hand, dropped or cancelled |
| `rest` | bringing anchored bodies home when the simulation comes to rest |

Forces arrive as Seiche's `ForceSetDescriptor`; the shifter fills in the
bodies, links and groups they work on. Which laws to offer, who may drag or pin,
and whether a move is saved are the host's decisions. A caller with recorded
layouts supplies its own body keys, because Seiche orders bodies by key.

The simulation runs in this process with the `engine` feature (on by default),
on a thread of its own with `actor`, or behind a `seiche::Transport`, as a web
worker does. Development is in <https://github.com/merely-made/scenograph>.
