//! How much detail each item gets: the representation its size and state earn, and which
//! items hold the limited seats for costly content.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use sceno::{InstanceId, Representation};
use scenograph::presentation::{RepresentationLadder, RepresentationState};

/// Remembers what each item last showed, so that a ladder's hysteresis has something to hold.
#[derive(Clone, Debug, Default)]
pub struct Choices {
    held: HashMap<InstanceId, Representation>,
}

impl Choices {
    /// Picks from the ladder and remembers the answer.
    pub fn choose(
        &mut self,
        instance: InstanceId,
        ladder: &RepresentationLadder,
        state: RepresentationState,
    ) -> Representation {
        let chosen = ladder.select(state, self.held.get(&instance));
        self.held.insert(instance, chosen.clone());
        chosen
    }

    pub fn held(&self, instance: InstanceId) -> Option<&Representation> {
        self.held.get(&instance)
    }

    pub fn forget(&mut self, instance: InstanceId) {
        self.held.remove(&instance);
    }

    pub fn clear(&mut self) {
        self.held.clear();
    }
}

/// A fixed number of seats handed out so that whoever keeps a seat keeps the same one.
#[derive(Clone, Debug)]
pub struct Seats<K> {
    owner: Vec<Option<K>>,
    last_owner: Vec<Option<K>>,
    seat_of: HashMap<K, usize>,
}

impl<K> Default for Seats<K> {
    fn default() -> Self {
        Self {
            owner: Vec::new(),
            last_owner: Vec::new(),
            seat_of: HashMap::new(),
        }
    }
}

/// What changed hands in one assignment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeatChanges<K> {
    pub released: Vec<usize>,
    pub taken: Vec<(usize, K)>,
}

impl<K> Default for SeatChanges<K> {
    fn default() -> Self {
        Self {
            released: Vec::new(),
            taken: Vec::new(),
        }
    }
}

impl<K: Copy + Eq + Hash> Seats<K> {
    pub fn with_capacity(seats: usize) -> Self {
        let mut out = Self::default();
        out.grow(seats);
        out
    }

    /// Adds seats. Seats are never taken away.
    pub fn grow(&mut self, seats: usize) {
        let seats = seats.max(self.owner.len());
        self.owner.resize(seats, None);
        self.last_owner.resize(seats, None);
    }

    pub fn capacity(&self) -> usize {
        self.owner.len()
    }

    pub fn len(&self) -> usize {
        self.seat_of.len()
    }

    pub fn is_empty(&self) -> bool {
        self.seat_of.is_empty()
    }

    pub fn seat(&self, key: K) -> Option<usize> {
        self.seat_of.get(&key).copied()
    }

    pub fn holders(&self) -> impl Iterator<Item = (K, usize)> + '_ {
        self.seat_of.iter().map(|(&key, &seat)| (key, seat))
    }

    /// Frees the seats of keys that are gone.
    pub fn release(&mut self, gone: impl Fn(K) -> bool) {
        for owner in &mut self.owner {
            if let Some(key) = *owner
                && gone(key)
            {
                self.seat_of.remove(&key);
                *owner = None;
            }
        }
    }

    /// Seats `chosen` in order of preference, as far as the seats go. A returning key gets
    /// its old seat back when nobody has taken it, so what was built there can be reused.
    pub fn assign(&mut self, chosen: &[K]) -> SeatChanges<K> {
        let keep: HashSet<K> = chosen.iter().copied().take(self.owner.len()).collect();
        let mut out = SeatChanges::default();
        for (seat, owner) in self.owner.iter_mut().enumerate() {
            if let Some(key) = *owner
                && !keep.contains(&key)
            {
                self.seat_of.remove(&key);
                *owner = None;
                out.released.push(seat);
            }
        }
        let mut free: Vec<usize> = (0..self.owner.len())
            .filter(|&seat| self.owner[seat].is_none())
            .collect();
        free.sort_by_key(|&seat| self.last_owner[seat].is_some());
        let left: HashMap<K, usize> = free
            .iter()
            .filter_map(|&seat| Some((self.last_owner[seat]?, seat)))
            .collect();
        let mut waiting = Vec::new();
        for &key in chosen.iter().take(self.owner.len()) {
            if self.seat_of.contains_key(&key) {
                continue;
            }
            match left.get(&key) {
                Some(&seat) if self.owner[seat].is_none() => self.sit(seat, key, &mut out),
                _ => waiting.push(key),
            }
        }
        free.retain(|&seat| self.owner[seat].is_none());
        for (key, seat) in waiting.into_iter().zip(free) {
            if !self.seat_of.contains_key(&key) {
                self.sit(seat, key, &mut out);
            }
        }
        out
    }

    fn sit(&mut self, seat: usize, key: K, out: &mut SeatChanges<K>) {
        self.owner[seat] = Some(key);
        self.last_owner[seat] = Some(key);
        self.seat_of.insert(key, seat);
        out.taken.push((seat, key));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scenograph::presentation::default_representation_ladder;

    #[test]
    fn a_seat_is_kept_while_its_owner_is_chosen() {
        let mut seats = Seats::with_capacity(3);
        assert_eq!(seats.assign(&[0, 1, 2]).taken.len(), 3);
        let held: Vec<_> = (0..3).map(|key| seats.seat(key).unwrap()).collect();
        assert_eq!(seats.assign(&[2, 0, 1]), SeatChanges::default());
        let swap = seats.assign(&[0, 3, 2]);
        assert_eq!(swap.released, [held[1]]);
        assert_eq!(swap.taken, [(held[1], 3)]);
        assert_eq!(
            (seats.seat(0), seats.seat(2)),
            (Some(held[0]), Some(held[2]))
        );
        assert_eq!(seats.seat(1), None);
        seats.assign(&[0, 1, 2, 3, 4, 5]);
        assert_eq!(seats.len(), 3);
    }

    #[test]
    fn growing_keeps_holders_and_a_released_seat_is_free_again() {
        let mut seats = Seats::with_capacity(2);
        seats.assign(&[0, 1]);
        seats.grow(4);
        seats.grow(1);
        assert_eq!(seats.capacity(), 4);
        assert_eq!(seats.assign(&[0, 1]), SeatChanges::default());
        seats.release(|key| key == 0);
        assert_eq!((seats.seat(0), seats.len()), (None, 1));
        seats.assign(&[1, 2, 3, 4]);
        assert_eq!(seats.len(), 4);
    }

    #[test]
    fn a_choice_holds_through_the_ladders_hysteresis() {
        let ladder = default_representation_ladder();
        let state = |zoom_level| RepresentationState {
            screen_width: 64.0,
            screen_height: 64.0,
            zoom_level,
            recency: 1.0,
            focused: false,
        };
        let mut choices = Choices::default();
        let (near, new) = (InstanceId(0), InstanceId(1));
        assert_eq!(
            choices.choose(near, &ladder, state(1.0)),
            Representation::Card
        );
        assert_eq!(
            choices.choose(near, &ladder, state(0.95)),
            Representation::Card
        );
        assert_eq!(
            choices.choose(new, &ladder, state(0.95)),
            Representation::Glyph
        );
        choices.forget(near);
        assert_eq!(
            choices.choose(near, &ladder, state(0.95)),
            Representation::Glyph
        );
    }
}
