//! A simulation behind a transport, as a web worker is.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::Duration;

use seiche::{PhysicsWorker, Transport};

use super::*;

struct Hub {
    worker: PhysicsWorker,
    inbox: VecDeque<Vec<u8>>,
}

#[derive(Clone)]
struct Loopback(Rc<RefCell<Hub>>);

impl Loopback {
    fn new() -> Self {
        Self(Rc::new(RefCell::new(Hub {
            worker: PhysicsWorker::new(|| Duration::ZERO),
            inbox: VecDeque::new(),
        })))
    }

    fn pump(&self) {
        let mut hub = self.0.borrow_mut();
        if let Some(update) = hub.worker.interval() {
            hub.inbox.push_back(update);
        }
    }
}

impl Transport for Loopback {
    fn send(&mut self, message: Vec<u8>) {
        let mut hub = self.0.borrow_mut();
        let replies = hub.worker.receive(&message).expect("a whole message");
        hub.inbox.extend(replies);
    }

    fn receive(&mut self) -> Option<Vec<u8>> {
        self.0.borrow_mut().inbox.pop_front()
    }
}

struct Silent;

impl Transport for Silent {
    fn send(&mut self, _message: Vec<u8>) {}

    fn receive(&mut self) -> Option<Vec<u8>> {
        None
    }
}

fn over(transport: impl Transport + 'static) -> Shifter {
    let physics = Physics::remote(Box::new(transport));
    Shifter::new(physics, Keys::Assigned, ShifterSettings::default())
}

#[test]
fn a_worker_settles_where_this_process_does() {
    let tables = tables(star(&grid()));
    let start = |mut shifter: Shifter, chosen| {
        shifter.set_forces(law(chosen));
        shifter.bind(SceneEpoch(1), &tables, &SceneBodies);
        shifter
    };
    let mut moved = 0;
    for chosen in PhysicsLaw::ALL {
        let mut here = start(Shifter::default(), chosen);
        run(&mut here, 40);
        let hub = Loopback::new();
        let mut there = start(over(hub.clone()), chosen);
        let mut turns = 0;
        while there.physics().pace().ticks < 40 {
            hub.pump();
            there.advance();
            turns += 1;
            assert!(turns < 4000, "{} never ran", chosen.id());
        }
        assert_eq!(bits(&there), bits(&here), "{}", chosen.id());
        moved += usize::from((0..14).any(|index| {
            let (x, y) = grid()[index as usize];
            !near(at(&here, index), Vec2::new(x, y), 1.0)
        }));
    }
    assert!(moved >= PhysicsLaw::ALL.len() / 2, "{moved} laws moved it");
}

#[test]
fn a_worker_that_never_answers_leaves_the_solved_places() {
    let mut shifter = over(Silent);
    shifter.set_forces(law(PhysicsLaw::Charge));
    shifter.bind(SceneEpoch(1), &tables(star(&grid())), &SceneBodies);
    run(&mut shifter, 30);
    for (index, &(x, y)) in grid().iter().enumerate() {
        assert_eq!(at(&shifter, index as u32), Vec2::new(x, y));
    }
}

/// A worker's answer can arrive after the scene it was about is gone.
#[test]
fn a_late_answer_from_a_worker_moves_nothing() {
    let hub = Loopback::new();
    let mut shifter = over(hub.clone());
    shifter.set_forces(law(PhysicsLaw::Charge));
    let first = tables(star(&grid()));
    shifter.bind(SceneEpoch(1), &first, &SceneBodies);
    for _ in 0..10 {
        hub.pump();
        shifter.advance();
    }
    hub.pump();
    shifter.pause();
    let far = tables(star(&[(9000.0, 0.0), (9100.0, 0.0)]));
    shifter.bind(SceneEpoch(2), &far, &SceneBodies);
    for _ in 0..5 {
        shifter.advance();
        assert_eq!(at(&shifter, 0), Vec2::new(9000.0, 0.0));
        assert_eq!(at(&shifter, 1), Vec2::new(9100.0, 0.0));
        hub.pump();
    }
    assert_eq!(shifter.position(InstanceId(5)), None);
}
