use super::*;

fn body(x: f32, y: f32) -> Rect {
    Rect::new(Vec2::new(x - 5.0, y - 5.0), Size2::new(10.0, 10.0))
}

fn wish(id: u32, x: f32, y: f32, sides: Sides) -> LabelWish {
    LabelWish {
        instance: InstanceId(id),
        body: body(x, y),
        text: Size2::new(40.0, 14.0),
        gap: 2.0,
        sides,
        squeeze: false,
    }
}

const VIEW: Size2 = Size2 { w: 200.0, h: 120.0 };

#[test]
fn an_earlier_wish_keeps_its_place() {
    let below = Sides::only(LabelSide::Below);
    let wishes = [
        wish(0, 50.0, 50.0, below),
        wish(1, 60.0, 50.0, below),
        wish(2, 150.0, 50.0, below),
    ];
    let placed = place_labels(wishes, &[], VIEW, &LabelSettings::default());
    let ids: Vec<u32> = placed.iter().map(|label| label.instance.0).collect();
    assert_eq!(ids, [0, 2]);
    assert_eq!(
        placed[0].rect,
        Rect::new(Vec2::new(30.0, 57.0), Size2::new(40.0, 14.0))
    );
}

#[test]
fn a_crowded_label_tries_its_other_sides_before_giving_up() {
    let obstacles = [body(50.0, 64.0)];
    let settings = LabelSettings::default();
    let place = |sides, settings: &LabelSettings| {
        place_labels([wish(0, 50.0, 50.0, sides)], &obstacles, VIEW, settings)
    };
    assert_eq!(
        place(Sides::starting(LabelSide::Below), &settings)[0].side,
        LabelSide::Above
    );
    assert!(place(Sides::only(LabelSide::Below), &settings).is_empty());
    let keep = LabelSettings {
        drop_crowded: false,
        ..settings
    };
    assert_eq!(
        place(Sides::only(LabelSide::Below), &keep)[0].side,
        LabelSide::Below
    );
}

#[test]
fn the_budget_bounds_the_labels_and_the_work() {
    let settings = LabelSettings {
        budget: 2,
        look_past: 3,
        ..LabelSettings::default()
    };
    let mut asked = 0;
    let wishes = (0..100).map(|index| {
        asked += 1;
        wish(index, 50.0, 50.0, Sides::only(LabelSide::Below))
    });
    assert_eq!(place_labels(wishes, &[], VIEW, &settings).len(), 1);
    assert_eq!(asked, 6, "two labels at three looks each");
    let none = LabelSettings {
        budget: 0,
        ..settings
    };
    let one = [wish(0, 50.0, 50.0, Sides::only(LabelSide::Below))];
    assert!(place_labels(one, &[], VIEW, &none).is_empty());
}

#[test]
fn a_label_kept_inside_moves_or_asks_for_shorter_text() {
    let inside = LabelSettings {
        inside: true,
        ..LabelSettings::default()
    };
    let edge = place_labels(
        [wish(0, 6.0, 50.0, Sides::only(LabelSide::Below))],
        &[],
        VIEW,
        &inside,
    );
    assert_eq!(edge[0].rect.origin.x, 0.0);
    let right = wish(0, 180.0, 50.0, Sides::only(LabelSide::Right));
    assert!(place_labels([right], &[], VIEW, &inside).is_empty());
    let squeezed = LabelWish {
        squeeze: true,
        ..right
    };
    let placed = place_labels([squeezed], &[], VIEW, &inside);
    assert_eq!(placed[0].rect.size.w, 13.0);
    assert!(placed[0].shortened);
}

#[test]
fn texts_are_cut_at_the_end_or_the_middle() {
    assert_eq!(cut_end("short", 5), "short");
    assert_eq!(cut_end("a longer name", 6), "a lon…");
    assert_eq!(cut_middle("short", 9), "short");
    let cut = cut_middle("Rust reference: the borrow checker chapter", 24);
    assert!(cut.starts_with("Rust") && cut.ends_with("chapter"), "{cut}");
    assert!(cut.contains(" … ") && cut.chars().count() <= 30, "{cut}");
}
