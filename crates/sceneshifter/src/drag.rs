//! Moving one body by hand.

use euclid::default::Point2D;
use sceno::Vec2;
use seiche::{Axes, Role};

use crate::bodies::{Body, BodyId};
use crate::shifter::Shifter;

/// A body held by a pointer or the keyboard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grab {
    pub body: BodyId,
    /// Where it was picked up.
    pub from: Vec2,
    /// Where it is held.
    pub at: Vec2,
}

impl Shifter {
    pub fn grabbed(&self) -> Option<Grab> {
        self.grab
    }

    /// Picks a body up. One body is held at a time.
    pub fn grab(&mut self, body: BodyId) -> bool {
        let Some((key, at)) = self
            .bodies
            .key(body)
            .zip(self.body_position(body))
            .filter(|_| self.grab.is_none())
        else {
            return false;
        };
        if !self.paused {
            self.release_parked();
            self.physics.pin(key, point(at));
            self.physics.set_dragging(true);
        }
        self.grab = Some(Grab { body, from: at, at });
        self.touch();
        true
    }

    /// Moves the held body to a world position.
    pub fn carry(&mut self, to: Vec2) -> bool {
        let Some(grab) = self
            .grab
            .as_mut()
            .filter(|_| to.x.is_finite() && to.y.is_finite())
        else {
            return false;
        };
        grab.at = to;
        if let Some(key) = self.bodies.key(grab.body).filter(|_| !self.paused) {
            self.physics.pin(key, point(to));
        }
        self.touch();
        true
    }

    /// Moves the held body by a world distance.
    pub fn carry_by(&mut self, by: Vec2) -> bool {
        self.grab
            .is_some_and(|grab| self.carry(Vec2::new(grab.at.x + by.x, grab.at.y + by.y)))
    }

    /// Lets go. The body then does what its role says: a seeded one stays, an anchored one
    /// goes home and a pinned one is home at once. Nothing is saved. A host that wants the
    /// move kept writes the returned place into its own scene.
    pub fn drop_grabbed(&mut self) -> Option<Grab> {
        let grab = self.grab.take()?;
        self.put_down(grab, grab.at);
        Some(grab)
    }

    /// Lets go and puts the body back where it was picked up.
    pub fn cancel_grab(&mut self) -> Option<Grab> {
        let grab = self.grab.take()?;
        self.put_down(grab, grab.from);
        Some(grab)
    }

    fn put_down(&mut self, grab: Grab, at: Vec2) {
        let Some(body) = self.bodies.get(grab.body) else {
            return;
        };
        let (key, at) = (body.key, on_axes(body, at, self.encoded));
        let role = self.roles.role(grab.body, body);
        let at = match role {
            Role::Pinned => body.home,
            Role::Anchored if self.paused => body.home,
            _ => at,
        };
        if !self.paused {
            self.physics.unpin(key);
            self.physics.set_dragging(false);
        }
        self.place(vec![(key, at)]);
        self.apply_roles();
        self.wake();
    }
}

/// A place with the scene's own value on each axis that encodes data.
pub(crate) fn on_axes(body: &Body, at: Vec2, encoded: Axes) -> Vec2 {
    Vec2::new(
        if encoded.x { body.home.x } else { at.x },
        if encoded.y { body.home.y } else { at.y },
    )
}

pub(crate) fn point(at: Vec2) -> Point2D<f32> {
    Point2D::new(at.x, at.y)
}
