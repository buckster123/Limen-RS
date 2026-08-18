//! Working memory, Wake afterimages, and the human-always-wins latch.

use std::collections::{HashMap, HashSet, VecDeque};

/// At most this many unpinned phenomena occupy Near+Mid.
pub const MAX_UNPINNED: usize = 5;
/// Afterimages before the oldest truly dies.
pub const MAX_WAKE: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PhenId(pub u64);

/// The six v1 types. Wake is a *state*, not a seventh type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Weather,
    Ribbon,
    Plate,
    Tone,
    Orb,
    Filament,
}

/// Where a kept object lives. Pins do not count against [`MAX_UNPINNED`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pin {
    Chest,
    Table,
    Wall,
}

/// Kinds the user has forgotten this session. Agent must not auto-respawn them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LatchKind {
    SensorBloom,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Afterimage {
    pub id: PhenId,
    pub kind: Kind,
}

/// Miller field: 5 unpinned, 12 wake, pins, latches.
#[derive(Debug, Default)]
pub struct Field {
    next_id: u64,
    unpinned: VecDeque<PhenId>,
    pins: HashMap<PhenId, Pin>,
    kinds: HashMap<PhenId, Kind>,
    wake: VecDeque<Afterimage>,
    latches: HashSet<LatchKind>,
}

impl Field {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn unpinned_len(&self) -> usize {
        self.unpinned.len()
    }

    pub fn wake_len(&self) -> usize {
        self.wake.len()
    }

    pub fn kind_of(&self, id: PhenId) -> Option<Kind> {
        self.kinds.get(&id).copied()
    }

    /// Spawn into Near+Mid. Oldest unpinned overflows into Wake when the cap is hit.
    /// Orbs count and they win: they still take a slot.
    pub fn spawn(&mut self, kind: Kind) -> (PhenId, Vec<Afterimage>) {
        let mut overflow = Vec::new();
        while self.unpinned.len() >= MAX_UNPINNED {
            if let Some(old) = self.unpinned.pop_front() {
                overflow.push(self.push_wake(old));
            } else {
                break;
            }
        }
        let id = PhenId(self.next_id);
        self.next_id += 1;
        self.kinds.insert(id, kind);
        self.unpinned.push_back(id);
        (id, overflow)
    }

    pub fn pin(&mut self, id: PhenId, pin: Pin) {
        self.unpinned.retain(|x| *x != id);
        self.pins.insert(id, pin);
    }

    /// Forget: demote to Wake. Optionally latch a kind so it will not auto-return.
    pub fn forget(&mut self, id: PhenId, latch: Option<LatchKind>) -> Option<Afterimage> {
        if !self.kinds.contains_key(&id) && !self.wake.iter().any(|a| a.id == id) {
            return None;
        }
        self.unpinned.retain(|x| *x != id);
        self.pins.remove(&id);
        if let Some(k) = latch {
            self.latches.insert(k);
        }
        Some(self.push_wake(id))
    }

    pub fn recall(&mut self, id: PhenId) -> Option<(PhenId, Vec<Afterimage>)> {
        let pos = self.wake.iter().position(|a| a.id == id)?;
        let img = self.wake.remove(pos)?;
        self.kinds.insert(id, img.kind);
        Some(self.reenter(id))
    }

    fn reenter(&mut self, id: PhenId) -> (PhenId, Vec<Afterimage>) {
        let mut overflow = Vec::new();
        while self.unpinned.len() >= MAX_UNPINNED {
            if let Some(old) = self.unpinned.pop_front() {
                overflow.push(self.push_wake(old));
            } else {
                break;
            }
        }
        self.unpinned.push_back(id);
        (id, overflow)
    }

    pub fn is_latched(&self, k: LatchKind) -> bool {
        self.latches.contains(&k)
    }

    /// Fresh session (`hello{new:true}`) clears latches. Pins and wake die with it.
    pub fn fresh(&mut self) {
        *self = Self {
            next_id: self.next_id,
            ..Self::default()
        };
    }

    fn push_wake(&mut self, id: PhenId) -> Afterimage {
        let kind = self.kinds.remove(&id).unwrap_or(Kind::Ribbon);
        self.unpinned.retain(|x| *x != id);
        let img = Afterimage { id, kind };
        self.wake.retain(|a| a.id != id);
        self.wake.push_back(img.clone());
        while self.wake.len() > MAX_WAKE {
            self.wake.pop_front();
        }
        img
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fifth_plus_one_overflows_oldest() {
        let mut f = Field::new();
        let mut ids = Vec::new();
        for _ in 0..5 {
            ids.push(f.spawn(Kind::Ribbon).0);
        }
        let (sixth, overflow) = f.spawn(Kind::Plate);
        assert_eq!(overflow.len(), 1);
        assert_eq!(overflow[0].id, ids[0]);
        assert_eq!(f.unpinned_len(), 5);
        assert_eq!(f.wake_len(), 1);
        assert!(f.kind_of(sixth).is_some());
    }

    #[test]
    fn pins_do_not_count() {
        let mut f = Field::new();
        let (id, _) = f.spawn(Kind::Plate);
        f.pin(id, Pin::Wall);
        for _ in 0..5 {
            f.spawn(Kind::Ribbon);
        }
        assert_eq!(f.unpinned_len(), 5);
        assert_eq!(f.wake_len(), 0);
    }

    #[test]
    fn forget_latches_sensor_bloom() {
        let mut f = Field::new();
        let (id, _) = f.spawn(Kind::Ribbon);
        f.forget(id, Some(LatchKind::SensorBloom));
        assert!(f.is_latched(LatchKind::SensorBloom));
        assert_eq!(f.wake_len(), 1);
        f.fresh();
        assert!(!f.is_latched(LatchKind::SensorBloom));
        assert_eq!(f.wake_len(), 0);
    }

    #[test]
    fn wake_hard_cap() {
        let mut f = Field::new();
        for _ in 0..(MAX_UNPINNED + MAX_WAKE + 3) {
            f.spawn(Kind::Ribbon);
        }
        assert_eq!(f.unpinned_len(), MAX_UNPINNED);
        assert_eq!(f.wake_len(), MAX_WAKE);
    }
}
