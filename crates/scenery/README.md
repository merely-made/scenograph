# scenery

The shared view of the Scenograph scene engine. Given a placed scene, it will
own the camera, viewport fitting, culling, representation choice, label
placement, picking and the conversion of standard marks to paint, so that a
host can display and move through a scene without constructing a graph.

It currently provides view-ephemeral reversible neighborhood focus (`focus::FocusSession`)
over [`sceno`](https://crates.io/crates/sceno),
[`scenotime`](https://crates.io/crates/scenotime),
[`scenograph`](https://crates.io/crates/scenograph) and
[`scenomise`](https://crates.io/crates/scenomise). Development is in
<https://github.com/merely-made/scenograph>.
