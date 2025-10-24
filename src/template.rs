use std::collections::BTreeSet;

use crate::chord::Chord;
use crate::degree::Degree;
use crate::interval::{Direction, Interval};
use crate::scale::Scale;

#[derive(Clone, Copy)]
pub struct ChordTemplate {
    pub root: Degree,
    pub intervals: &'static [(Direction, Interval)],
}

impl ChordTemplate {
    pub const fn major_triad(root: Degree) -> Self {
        use Direction::*;
        use Interval::*;

        Self {
            root,
            intervals: &[(Ascending, M3), (Ascending, P5)],
        }
    }

    pub fn build_on(&self, scale: Scale, octave: i8) -> anyhow::Result<Chord> {
        let Self { root, intervals } = self;
        let root_note = scale.degree2name(*root).octave(octave)?;
        let nonroot_notes = intervals
            .iter()
            .map(|(direction, interval)| root_note.step(interval.half_steps(*direction)).unwrap());

        let mut notes = BTreeSet::new();
        notes.insert(root_note);
        notes.extend(nonroot_notes);

        notes.try_into()
    }
}

pub struct DiadTemplate {
    pub root: Degree,
    // always up
    pub interval: Interval,
}

impl DiadTemplate {
    pub const fn new(root: Degree, interval: Interval) -> Self {
        Self { root, interval }
    }

    pub fn build_on(&self, scale: Scale, octave: i8) -> anyhow::Result<Chord> {
        let Self { root, interval } = self;
        let lower = scale.degree2name(*root).octave(octave)?;
        let higher = lower.step(interval.half_steps(Direction::Ascending))?;

        Chord::new(lower, higher)
    }
}
