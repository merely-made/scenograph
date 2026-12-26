# scenery

The shared view of the Scenograph scene engine. Given a placed scene, it owns
the camera, viewport fitting, culling, representation choice, label placement
and picking, so that a host can display and move through a scene without
constructing a graph.

A host mounts a `SceneView`, hands it a scene with `present`, and reads the
frame back. Every item has one `ItemGeometry` in a frame. Painting, clicks,
link ends, label room and accessibility bounds all come from that record, and
one `StackKey` order decides both what is painted on top and what a click
reaches. References (`ItemRef`) are good for one mounted view and one scene
epoch, and a click carries the stamp of the frame it was aimed at.

| Module | Holds |
| --- | --- |
| `camera` | projection and its inverse, zoom about a point, orbit, glide, saved views |
| `fit` | one fit with settings, and the presets `map`, `board` and `swatch` |
| `geometry`, `order` | the projected record of an item and the stacking order |
| `cull`, `choice`, `labels` | what is in view, how much detail it gets, and its label |
| `links` | link ends, parallel lanes, loops, distances |
| `hit` | picking, marquees, keyboard traversal, accessibility stops |
| `carry` | what a selection means after the scene is rebuilt |
| `view` | the mounted view |
| `slots` | live content in items: the host answers with content or a refusal |
| `gesture` | pointers, touch, wheel and keys as requests the host may drop, with every binding a setting |
| `paint` | a frame as `paint_list_api` commands, back to front (feature `paint`, on by default) |
| `focus` | reversible neighbourhood focus (feature `focus`, on by default) |
| `spatial` | scenes on terrain: the interface a 3D renderer fills, cards with their elevation, and a height field that needs no device (feature `spatial`) |

`cargo run -p scenery --example gallery -- <font.ttf> <picture.png>` paints
every standard mark, a tilted view, and a scene inside a document inside a
scene, with no window.

`cargo run -p scenery --example hill --features spatial -- <picture.png>` turns
the camera around a hill that hides a card.

Without default features the crate needs only
[`sceno`](https://crates.io/crates/sceno),
[`scenotime`](https://crates.io/crates/scenotime) and
[`scenograph`](https://crates.io/crates/scenograph). Development is in
<https://github.com/merely-made/scenograph>.
