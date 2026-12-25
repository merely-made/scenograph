//! Which layer things land in, judged from the commands.

use super::*;

/// Three cards in a row with the middle one overlapping both, and one far away.
fn row() -> (SceneTables, [InstanceId; 4]) {
    let mut scene = SceneBuilder::new();
    let ids = [
        scene.card("a", 100.0, 100.0),
        scene.card("b", 115.0, 100.0),
        scene.card("c", 130.0, 100.0),
        scene.card("d", 250.0, 100.0),
    ];
    (tables(scene.build()), ids)
}

fn colours(ids: &[InstanceId]) -> Flat {
    let color = |index: usize| ColorF::new(index as f32 * 0.2 + 0.1, 0.5, 0.0, 1.0);
    Flat(
        ids.iter()
            .enumerate()
            .map(|(index, &id)| (id, color(index)))
            .collect(),
    )
}

fn filled(
    view: &SceneView,
    wanted: &[InstanceId],
    content: impl Fn(&SlotAsk) -> SlotAnswer<SlotContent>,
) -> Slots<SlotContent> {
    let mut slots = Slots::new(0, SlotSettings::default());
    let wishes: Vec<SlotWish> = wanted.iter().map(|&id| SlotWish::new(id)).collect();
    slots.refresh(view, &wishes, &mut |ask: &SlotAsk| content(ask));
    slots
}

fn answer(content: SlotContent) -> SlotAnswer<SlotContent> {
    SlotAnswer::Content {
        content,
        measured: None,
    }
}

/// Which layer draws each colour.
fn layer_of(frame: &PresentedFrame, color: ColorF) -> Option<usize> {
    frame.layers.iter().position(|layer| match layer {
        Layer::Paint { commands, .. } => frame.commands[commands.clone()]
            .iter()
            .any(|command| matches!(command, PaintCmd::DrawRect(rect) if rect.color == color)),
        Layer::Hosted(_) => false,
    })
}

#[test]
fn a_plain_scene_is_one_layer_and_hosted_content_splits_only_what_overlaps_it() {
    let (tables, ids) = row();
    let view = mounted(&tables, Camera::default());
    let looks = colours(&ids);
    let frame = paint_with(&view, &tables, None, &looks);
    assert_eq!(frame.layers.len(), 1);

    let slots = filled(&view, &ids[..1], |_| answer(SlotContent::Hosted));
    let frame = paint_with(&view, &tables, Some(&slots), &looks);
    let kinds: Vec<bool> = frame
        .layers
        .iter()
        .map(|layer| matches!(layer, Layer::Hosted(_)))
        .collect();
    assert_eq!(kinds, [false, true, false]);
    let at = |index: usize| layer_of(&frame, looks.0[&ids[index]]);
    // The body under the content is below it. The card over it is above, and so is the card
    // over that one. The far card stays below.
    assert_eq!(
        [at(0), at(1), at(2), at(3)],
        [Some(0), Some(2), Some(2), Some(0)]
    );
    assert!(balanced_layers(&frame));
}

#[test]
fn many_hosted_slots_that_do_not_meet_share_a_layer() {
    let mut scene = SceneBuilder::new();
    let ids: Vec<InstanceId> = (0..8)
        .map(|n| scene.card("s", 20.0 + n as f32 * 35.0, 100.0))
        .collect();
    let tables = tables(scene.build());
    let view = mounted(&tables, Camera::default());
    let slots = filled(&view, &ids, |_| answer(SlotContent::Hosted));
    let frame = paint_with(&view, &tables, Some(&slots), &colours(&ids));
    assert_eq!(frame.hosted.len(), 8);
    let paints = frame
        .layers
        .iter()
        .filter(|layer| matches!(layer, Layer::Paint { .. }));
    assert_eq!(paints.count(), 1);
}

#[test]
fn a_frame_inside_a_frame_keeps_its_layers_and_every_clip() {
    let (inner_tables, ids) = row();
    let inner_view = mounted(&inner_tables, Camera::flat(Vec2::new(-90.0, -90.0), 1.0));
    let looks = colours(&ids);
    let inner_slots = filled(&inner_view, &ids[..1], |_| answer(SlotContent::Hosted));
    let inner = Arc::new(paint_with(
        &inner_view,
        &inner_tables,
        Some(&inner_slots),
        &looks,
    ));

    let (tables, outer) = row();
    let view = mounted(&tables, Camera::flat(Vec2::ZERO, 2.0));
    let slots = filled(&view, &outer[..1], |_| {
        answer(SlotContent::Frame(Arc::clone(&inner)))
    });
    let frame = paint_with(&view, &tables, Some(&slots), &colours(&[]));
    assert!(balanced_layers(&frame));
    let [hosted] = &frame.hosted[..] else {
        panic!("one hosted slot, from inside");
    };
    // The inner card's corner is at (0, 0) in the inner view, which is the corner of the
    // outer card: (90, 90) at twice the size.
    assert_eq!(
        hosted.slot.to_view.apply(Vec2::ZERO),
        Vec2::new(180.0, 180.0)
    );
    assert_eq!(hosted.clips.len(), 2);
    let outer_clip = hosted.clips[0]
        .outline
        .mapped_bounds(&hosted.clips[0].to_view);
    assert_eq!(
        outer_clip,
        Some(Rect::new(Vec2::new(180.0, 180.0), Size2::new(40.0, 40.0)))
    );
    assert_eq!(hosted.clips[1].to_view.stretch(), 2.0);
    let above = layer_of(&frame, looks.0[&ids[1]]);
    let below = layer_of(&frame, looks.0[&ids[0]]);
    assert_eq!((below, above), (Some(0), Some(2)));
}

#[test]
fn a_texture_paints_in_place_with_no_layer_of_its_own() {
    let (tables, ids) = row();
    for camera in [
        Camera::default(),
        Camera {
            yaw: 0.4,
            tilt: 0.55,
            ..Camera::default()
        },
    ] {
        let view = mounted(&tables, camera);
        let slots = filled(&view, &ids[1..2], |_| {
            answer(SlotContent::Texture {
                key: 7,
                content_generation: Some(3),
            })
        });
        let frame = paint_with(&view, &tables, Some(&slots), &colours(&ids));
        assert_eq!(frame.layers.len(), 1);
        assert!(balanced_layers(&frame));
        let textures = frame.commands.iter().filter(|command| {
            matches!(command, PaintCmd::DrawExternalTexture(item)
                if item.texture_key == 7 && item.content_generation == Some(3))
        });
        assert_eq!(textures.count(), 1);
    }
}

#[test]
fn a_painter_of_ones_own_is_given_every_part_in_order() {
    #[derive(Default)]
    struct Named(Vec<String>);
    impl Painter for Named {
        fn ground(&mut self, _shape: &GroundShape, _out: &mut Canvas) {
            self.0.push("ground".into());
        }
        fn link(&mut self, _link: &LinkGeometry, _out: &mut Canvas) {
            self.0.push("link".into());
        }
        fn item(&mut self, item: &ItemGeometry, _out: &mut Canvas) {
            self.0.push(format!("item {}", item.instance.0));
        }
        fn item_over(&mut self, item: &ItemGeometry, _filled: bool, _out: &mut Canvas) {
            self.0.push(format!("over {}", item.instance.0));
        }
        fn overlay(&mut self, _out: &mut Canvas) {
            self.0.push("overlay".into());
        }
    }
    let mut scene = SceneBuilder::new();
    let a = scene.card("a", 100.0, 100.0);
    let b = scene.card("b", 160.0, 100.0);
    scene.link(a, b);
    scene.at(a).layer = 1;
    scene.scene.regions.push(Region {
        members: vec![a, b],
        space: Scene::WORLD,
        contour: Some(Footprint::Circle { radius: 60.0 }),
        label: None,
        confidence: 1.0,
    });
    let tables = tables(scene.build());
    let view = mounted(&tables, Camera::default());
    let mut painter = Named::default();
    paint_view(&view, None, &mut painter);
    assert_eq!(
        painter.0,
        [
            "ground", "link", "item 1", "over 1", "item 0", "over 0", "overlay"
        ]
    );
}
