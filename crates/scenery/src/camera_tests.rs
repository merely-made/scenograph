use super::*;
use crate::test_scenes::Seeded;

fn close(a: Vec2, b: Vec2, by: f32) {
    assert!(
        (a.x - b.x).abs() <= by && (a.y - b.y).abs() <= by,
        "{a:?} {b:?}"
    );
}

#[test]
fn projection_and_its_inverse_agree_at_the_limits() {
    let limits = CameraLimits::default();
    let mut seed = Seeded::new(1);
    let mut furthest = 0.0_f32;
    for zoom in [limits.smallest_fit, limits.zoom.0, 1.0, limits.zoom.1] {
        for tilt in [limits.tilt.0, 0.55, limits.tilt.1] {
            for turn in 0..=16 {
                let yaw = std::f32::consts::TAU * turn as f32 / 16.0;
                for _ in 0..40 {
                    let mut camera = Camera {
                        offset: Vec2::ZERO,
                        zoom,
                        yaw,
                        tilt,
                    };
                    let middle = Vec2::new(800.0, 450.0);
                    camera.hold_at(seed.point(2_000.0 / zoom.max(0.05)), middle);
                    let at = Vec2::new(seed.range(0.0, 1600.0), seed.range(0.0, 900.0));
                    let back = camera.to_screen(camera.to_world(at));
                    furthest = furthest.max((back.x - at.x).abs().max((back.y - at.y).abs()));
                }
            }
        }
    }
    assert!(furthest < 0.01, "{furthest} px");
}

#[test]
fn the_ground_map_is_the_projection() {
    let camera = Camera {
        offset: Vec2::new(40.0, -12.0),
        zoom: 1.7,
        yaw: 0.6,
        tilt: 0.55,
    };
    let projector = camera.projector().unwrap();
    let mut seed = Seeded::new(2);
    for _ in 0..50 {
        let at = seed.point(500.0);
        close(
            projector.ground(at),
            projector.ground_affine().apply(at),
            0.001,
        );
    }
}

#[test]
fn zooming_and_orbiting_hold_the_point_under_the_pointer() {
    let mut camera = Camera {
        offset: Vec2::new(311.0, 87.0),
        zoom: 0.8,
        yaw: 0.4,
        tilt: 0.7,
    };
    let at = Vec2::new(612.0, 230.0);
    let under = camera.to_world(at);
    camera.zoom_about(at, 2.3);
    assert_eq!(camera.zoom, 2.3);
    close(camera.to_screen(under), at, 0.01);
    camera.orbit_about(at, 1.9, 0.3);
    assert_eq!((camera.yaw, camera.tilt), (1.9, 0.3));
    close(camera.to_screen(under), at, 0.01);
}

#[test]
fn resizing_keeps_the_middle() {
    let mut camera = Camera::flat(Vec2::new(10.0, 20.0), 1.5);
    let middle = camera.to_world(Vec2::new(400.0, 300.0));
    camera.resize(Size2::new(800.0, 600.0), Size2::new(1000.0, 500.0));
    close(camera.to_screen(middle), Vec2::new(500.0, 250.0), 0.001);
}

#[test]
fn a_wide_scene_lowers_the_zoom_floor_to_its_own_fit() {
    let limits = CameraLimits::default();
    assert_eq!(limits.hold_zoom(0.01, None), 0.1);
    assert_eq!(limits.hold_zoom(0.01, Some(0.02)), 0.02);
    assert_eq!(limits.hold_zoom(0.01, Some(0.5)), 0.1);
    assert_eq!(limits.hold_zoom(0.000_01, Some(0.000_01)), 0.001);
    assert_eq!(limits.hold_zoom(90.0, None), 8.0);
    assert_eq!(limits.hold_zoom(f32::NAN, None), 1.0);
    assert_eq!(limits.hold_tilt(0.0), 0.05);
}

#[test]
fn a_camera_that_cannot_project_is_refused() {
    let broken = [
        Camera::flat(Vec2::ZERO, 0.0),
        Camera::flat(Vec2::ZERO, f32::NAN),
        Camera::flat(Vec2::new(f32::INFINITY, 0.0), 1.0),
        Camera {
            tilt: 0.0,
            ..Camera::default()
        },
        Camera {
            tilt: 1.2,
            ..Camera::default()
        },
    ];
    assert!(broken.iter().all(|camera| camera.projector().is_none()));
}

#[test]
fn a_glide_runs_its_reach_and_stops() {
    let settings = GlideSettings::default();
    let mut camera = Camera::default();
    let mut glide = Glide {
        velocity: Vec2::new(12.0, -3.0),
    };
    let mut steps = 0;
    while glide.step(&mut camera, &settings) {
        steps += 1;
        assert!(steps < 100);
    }
    let left = 0.05 * settings.reach();
    assert!((camera.offset.x - 12.0 * settings.reach()).abs() <= left);
    assert!(!glide.is_moving());
}

#[test]
fn a_saved_view_reopens_on_the_same_point_in_another_pane() {
    let camera = Camera {
        offset: Vec2::new(120.0, 60.0),
        zoom: 1.4,
        yaw: 0.3,
        tilt: 0.6,
    };
    let saved = SavedView::new(camera, Size2::new(800.0, 600.0));
    let json = serde_json::to_string(&saved).unwrap();
    let read: SavedView = serde_json::from_str(&json).unwrap();
    assert_eq!(read, saved);
    let limits = CameraLimits::default();
    let opened = read.open(Size2::new(400.0, 900.0), &limits).unwrap();
    let middle = camera.to_world(Vec2::new(400.0, 300.0));
    close(opened.to_screen(middle), Vec2::new(200.0, 450.0), 0.01);
    assert_eq!((opened.yaw, opened.tilt), (0.3, 0.6));
}

#[test]
fn a_view_saved_without_yaw_or_tilt_opens_flat() {
    let json = r#"{"version":1,"camera":{"offset":{"x":3.0,"y":4.0},"zoom":2.0}}"#;
    let saved: SavedView = serde_json::from_str(json).unwrap();
    let opened = saved
        .open(Size2::new(10.0, 10.0), &CameraLimits::default())
        .unwrap();
    assert_eq!(opened, Camera::flat(Vec2::new(3.0, 4.0), 2.0));
    let newer = SavedView {
        version: SAVED_VIEW_VERSION + 1,
        ..saved
    };
    assert_eq!(
        newer.open(Size2::new(10.0, 10.0), &CameraLimits::default()),
        None
    );
}
