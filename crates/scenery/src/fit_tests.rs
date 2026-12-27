use super::*;

#[test]
fn a_fractional_leaf_keeps_the_specimen_fit_bit_for_bit() {
    let size = Size2::new(420., 150.);
    let margin = Vec2::new(35., 27.5);
    let least = Size2::new(1., 1.);
    for (lo, hi) in [
        (Vec2::ZERO, Vec2::ZERO),
        (Vec2::new(-35.125, 13.), Vec2::new(711.25, 13.)),
        (Vec2::new(7., -120.3), Vec2::new(7., 395.2)),
        (Vec2::new(3.25, 78210.2), Vec2::new(6.1, 78210.6)),
    ] {
        let fit = centred_units([lo, hi], size, margin, least).unwrap();
        let scale = (350. / (hi.x - lo.x).max(1.)).min(95. / (hi.y - lo.y).max(1.));
        for p in [lo, hi, Vec2::new(lo.x, hi.y)] {
            let got = fit(p);
            let x = 0.5 + (p.x - (lo.x + hi.x) * 0.5) * scale / 420.;
            let y = 0.5 + (p.y - (lo.y + hi.y) * 0.5) * scale / 150.;
            assert_eq!(
                [got.x.to_bits(), got.y.to_bits()],
                [x.to_bits(), y.to_bits()]
            );
        }
    }
    assert!(centred_units([], size, margin, least).is_none());
}
use crate::test_scenes::Seeded;

/// Cartography's `middle_and_zoom`, as it stood before this crate replaced it.
fn old_map_fit(camera: &Camera, size: Size2, points: &[Vec2]) -> (f32, Vec2) {
    let (sin, cos) = camera.yaw.sin_cos();
    let (mut low, mut high) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
    for p in points {
        let across = p.x * cos - p.y * sin;
        let down = (p.x * sin + p.y * cos) * camera.tilt;
        low = (low.0.min(across), low.1.min(down));
        high = (high.0.max(across), high.1.max(down));
    }
    let zoom = (size.w / (high.0 - low.0 + 320.0))
        .min(size.h / (high.1 - low.1 + 320.0))
        .clamp(0.001, 8.0);
    let middle = (low.0 * 0.5 + high.0 * 0.5, low.1 * 0.5 + high.1 * 0.5);
    let offset = Vec2::new(
        size.w * 0.5 - middle.0 * zoom,
        size.h * 0.5 - middle.1 * zoom,
    );
    (zoom, offset)
}

/// Cartography's `BoardFit::transform` at zoom 1 and no pan.
fn old_board_fit(bounds: Rect, size: Size2, insets: Insets) -> (f32, Vec2) {
    let (w, h) = (bounds.size.w, bounds.size.h);
    let across = size.w - insets.left - insets.right;
    let scale = (across / w.max(1.0))
        .min((size.h - insets.top - insets.bottom) / h.max(1.0))
        .min(1.0);
    let x = insets.left + (across - w * scale) * 0.5 - bounds.origin.x * scale;
    (scale, Vec2::new(x, insets.top - bounds.origin.y * scale))
}

fn same(camera: Camera, (zoom, offset): (f32, Vec2)) {
    let near = |a: f32, b: f32| (a - b).abs() <= 1e-4 * a.abs().max(b.abs()).max(1.0);
    assert!(
        near(camera.zoom, zoom)
            && near(camera.offset.x, offset.x)
            && near(camera.offset.y, offset.y),
        "{camera:?} {zoom} {offset:?}"
    );
}

#[test]
fn the_map_preset_gives_the_maps_old_numbers() {
    let mut seed = Seeded::new(3);
    let mut cases: Vec<(Camera, Size2, Vec<Vec2>)> = vec![
        // The fixtures of Cartography's own framing tests.
        (
            Camera::default(),
            Size2::new(460.0, 320.0),
            vec![Vec2::new(4000.0, -2600.0), Vec2::new(6000.0, -2000.0)],
        ),
        (
            Camera::default(),
            Size2::new(800.0, 600.0),
            vec![Vec2::new(-250.0, -70.0), Vec2::new(250.0, 70.0)],
        ),
        (
            Camera {
                yaw: std::f32::consts::FRAC_PI_2,
                tilt: 0.55,
                ..Camera::default()
            },
            Size2::new(800.0, 600.0),
            vec![Vec2::new(0.0, -1200.0), Vec2::new(0.0, 1200.0)],
        ),
        (
            Camera::default(),
            Size2::new(800.0, 600.0),
            vec![Vec2::ZERO],
        ),
        (
            Camera::default(),
            Size2::new(800.0, 600.0),
            vec![Vec2::new(-9e6, 0.0), Vec2::new(9e6, 0.0)],
        ),
    ];
    for _ in 0..200 {
        let camera = Camera {
            offset: seed.point(500.0),
            zoom: seed.range(0.1, 8.0),
            yaw: seed.range(-6.0, 6.0),
            tilt: seed.range(0.05, 1.0),
        };
        let size = Size2::new(seed.range(50.0, 2000.0), seed.range(50.0, 1500.0));
        let points = (0..1 + seed.below(8)).map(|_| seed.point(5000.0)).collect();
        cases.push((camera, size, points));
    }
    for (camera, size, points) in cases {
        let fitted = fit_points(&camera, size, points.clone(), &FitSettings::map()).unwrap();
        same(fitted, old_map_fit(&camera, size, &points));
        assert_eq!((fitted.yaw, fitted.tilt), (camera.yaw, camera.tilt));
    }
}

#[test]
fn the_board_preset_gives_the_boards_old_numbers() {
    let mut seed = Seeded::new(4);
    for _ in 0..200 {
        let bounds = Rect::new(
            seed.point(900.0),
            Size2::new(seed.range(0.0, 3000.0), seed.range(0.0, 2000.0)),
        );
        let size = Size2::new(seed.range(300.0, 2000.0), seed.range(300.0, 1500.0));
        let insets = Insets {
            left: seed.range(0.0, 60.0),
            right: seed.range(0.0, 60.0),
            top: seed.range(0.0, 90.0),
            bottom: seed.range(0.0, 60.0),
        };
        let settings = FitSettings::board(insets);
        let fitted = fit_rect(&Camera::default(), size, bounds, &settings).unwrap();
        same(fitted, old_board_fit(bounds, size, insets));
    }
}

#[test]
fn a_swatch_fits_its_bodies_inside_the_inset() {
    let rect = Rect::new(Vec2::new(10.0, 10.0), Size2::new(40.0, 10.0));
    let size = Size2::new(200.0, 100.0);
    let fitted = fit_rect(&Camera::default(), size, rect, &FitSettings::swatch(8.0)).unwrap();
    assert_eq!(fitted.zoom, 184.0 / 40.0);
    let left = fitted.to_screen(rect.origin);
    let right = fitted.to_screen(far_corner(rect));
    assert!((left.x - 8.0).abs() < 1e-3 && (right.x - 192.0).abs() < 1e-3);
    assert!(
        (left.y + right.y - 100.0).abs() < 1e-3,
        "centred down the leaf"
    );
}

#[test]
fn bodies_of_a_fixed_size_get_room_at_any_zoom() {
    let settings = FitSettings::default();
    let camera = Camera::default();
    let mut extent = Extent::new(&camera, &settings).unwrap();
    for x in [0.0, 1000.0] {
        extent.add_fixed(Vec2::new(x, 0.0), Size2::new(60.0, 20.0));
    }
    let fitted = extent
        .fit(&camera, Size2::new(500.0, 300.0), &settings)
        .unwrap();
    assert!((fitted.to_screen(Vec2::ZERO).x - 30.0).abs() < 1e-3);
    assert!((fitted.to_screen(Vec2::new(1000.0, 0.0)).x - 470.0).abs() < 1e-3);
}

#[test]
fn alignment_puts_spare_room_on_the_chosen_side() {
    let rect = Rect::new(Vec2::new(5.0, 7.0), Size2::new(10.0, 10.0));
    let at = |align| {
        let settings = FitSettings {
            scale: (None, Some(1.0)),
            align: (align, align),
            ..FitSettings::default()
        };
        let size = Size2::new(100.0, 50.0);
        let fitted = fit_rect(&Camera::default(), size, rect, &settings).unwrap();
        fitted.to_screen(rect.origin)
    };
    assert_eq!(at(Align::Start), Vec2::new(0.0, 0.0));
    assert_eq!(at(Align::Centre), Vec2::new(45.0, 20.0));
    assert_eq!(at(Align::End), Vec2::new(90.0, 40.0));
}

#[test]
fn nothing_to_show_or_no_room_leaves_the_camera_alone() {
    let settings = FitSettings::map();
    let size = Size2::new(800.0, 600.0);
    let camera = Camera::default();
    assert_eq!(fit_points(&camera, size, [], &settings), None);
    let broken = [Vec2::new(f32::NAN, 0.0)];
    assert_eq!(fit_points(&camera, size, broken, &settings), None);
    let board = FitSettings::board(Insets::all(400.0));
    let rect = Rect::new(Vec2::ZERO, Size2::new(10.0, 10.0));
    assert_eq!(
        fit_rect(&camera, Size2::new(300.0, 300.0), rect, &board),
        None
    );
}
