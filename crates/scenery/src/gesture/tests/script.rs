//! One recorded script, whose requests must come out the same on every host.

use super::*;

fn recorded() -> Vec<Input> {
    let mut inputs = vec![
        down(Button::Left, 100.0, 100.0, Modifiers::NONE),
        up(101.0, 100.0),
    ];
    let wheel = |x, y, dy| Input::Wheel {
        at: Vec2::new(x, y),
        delta: Vec2::new(0.0, dy),
        held: Modifiers::NONE,
    };
    inputs.extend([wheel(120.0, 90.0, -53.0), wheel(260.0, 200.0, 17.0)]);
    inputs.push(down(Button::Left, 300.0, 200.0, Modifiers::ALT));
    inputs.extend((1..30).map(|step| to(300.0 + step as f32 * 3.7, 200.0 + step as f32 * 1.9)));
    inputs.push(up(411.0, 257.0));
    inputs.push(finger(1, 80.0, 90.0));
    inputs.push(finger(2, 180.0, 190.0));
    inputs.extend((1..20).map(|step| Input::Move {
        pointer: 1 + step % 2,
        at: Vec2::new(80.0 + step as f32 * 4.3, 90.0 + step as f32 * 2.1),
        held: Modifiers::NONE,
    }));
    inputs.extend([up(150.0, 120.0), Input::Cancel { pointer: 2 }]);
    inputs.push(down(Button::Right, 10.0, 10.0, Modifiers::NONE));
    inputs.extend([to(210.0, 190.0), up(220.0, 200.0)]);
    inputs.push(Input::Key {
        key: Key::Next,
        held: Modifiers::NONE,
    });
    inputs
}

/// The bits of every number, so that no rounding can hide a difference.
fn digest(requests: &[ViewRequest]) -> u64 {
    let mut hash = 0xCBF2_9CE4_8422_2325_u64;
    let mut take = |value: u64| {
        for byte in value.to_le_bytes() {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01B3);
        }
    };
    for request in requests {
        match request {
            ViewRequest::Camera(camera) => {
                for part in [
                    camera.offset.x,
                    camera.offset.y,
                    camera.zoom,
                    camera.yaw,
                    camera.tilt,
                ] {
                    take(u64::from(part.to_bits()));
                }
            },
            other => {
                for byte in format!("{other:?}").bytes() {
                    take(u64::from(byte));
                }
            },
        }
    }
    hash
}

#[test]
fn a_recorded_script_asks_for_the_same_on_every_host() {
    let mut stage = plain();
    let requests = stage.ask(recorded());
    let cameras = requests
        .iter()
        .filter(|request| matches!(request, ViewRequest::Camera(_)))
        .count();
    assert_eq!((requests.len(), cameras), (55, 51));
    assert_eq!(digest(&requests), 0xD8BC_E4FF_5584_8D89);
}
