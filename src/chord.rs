use core::cmp::Ordering;
use std::collections::BTreeSet;

use anyhow::ensure;
use wmidi::Note;

use crate::note_ext::NoteExt;

#[derive(Clone, Debug, PartialEq)]
pub struct Chord {
    notes: BTreeSet<Note>,
}

impl Chord {
    pub fn new(first: Note, second: Note) -> anyhow::Result<Self> {
        ensure!(
            first != second,
            "a chord must contain at least two different notes"
        );

        let mut notes = BTreeSet::new();
        notes.insert(first);
        notes.insert(second);

        Ok(Self { notes })
    }

    pub fn add(&mut self, note: Note) {
        self.notes.insert(note);
    }

    pub fn transpose(&mut self, half_steps: i8) -> anyhow::Result<()> {
        let mut new_notes = BTreeSet::new();
        for note in self.notes() {
            new_notes.insert(note.step(half_steps)?);
        }

        self.notes = new_notes;

        Ok(())
    }

    pub fn lead_to(&self, other: &Chord) -> anyhow::Result<Vec<Chord>> {
        ensure!(
            self.spans_less_than_one_octave(),
            "cannot lead voice a chord that spans one octave"
        );

        let mut min_distance = self.distance(other);
        let mut temp = self.clone();
        while temp.invert_down().is_ok() {}

        let mut candidates = vec![];
        loop {
            let distance = temp.distance(other);

            match distance.cmp(&min_distance) {
                Ordering::Less => {
                    candidates.clear();
                    candidates.push(temp.clone());

                    min_distance = distance;
                }
                Ordering::Equal => {
                    candidates.push(temp.clone());
                }
                Ordering::Greater => {}
            }

            if temp.invert_up().is_err() {
                break;
            }
        }

        Ok(candidates)
    }

    pub fn distance(&self, other: &Chord) -> u16 {
        let mut distance = 0;
        for (lhs, rhs) in self.notes.iter().rev().zip(other.notes.iter().rev()) {
            distance += (lhs.distance(*rhs) as i16).unsigned_abs();
        }

        distance
    }

    pub fn invert_down(&mut self) -> anyhow::Result<()> {
        ensure!(
            self.spans_less_than_one_octave(),
            "cannot invert a chord that spans one octave or more"
        );

        let highest = self.highest();

        let new_lowest = highest.step(-12)?;
        self.notes.remove(&highest);
        self.notes.insert(new_lowest);

        Ok(())
    }

    pub fn invert_up(&mut self) -> anyhow::Result<()> {
        ensure!(
            self.spans_less_than_one_octave(),
            "cannot invert a chord that spans one octave or more"
        );

        let lowest = self.lowest();

        let new_highest = lowest.step(12)?;
        self.notes.remove(&lowest);
        self.notes.insert(new_highest);

        Ok(())
    }

    pub fn lowest(&self) -> Note {
        *self.notes.first().unwrap()
    }

    pub fn highest(&self) -> Note {
        *self.notes.last().unwrap()
    }

    pub fn notes(&self) -> impl Iterator<Item = Note> + '_ {
        self.notes.iter().copied()
    }

    pub fn len(&self) -> usize {
        self.notes.len()
    }

    fn spans_less_than_one_octave(&self) -> bool {
        self.highest().distance(self.lowest()) < 12
    }
}

impl TryFrom<BTreeSet<Note>> for Chord {
    type Error = anyhow::Error;

    fn try_from(notes: BTreeSet<Note>) -> Result<Self, Self::Error> {
        ensure!(
            notes.len() >= 2,
            "a chord must have at least two different notes"
        );

        Ok(Self { notes })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance() {
        use Note::*;

        assert_eq!(6, chord([F4, A4, C5]).distance(&chord([G4, B4, D5])));
        assert_eq!(6, chord([G4, B4, D5]).distance(&chord([F4, A4, C5])));
        assert_eq!(6, chord([F4, A4, C5]).distance(&chord([D4, G4, B4])));
    }

    #[test]
    fn voice_leading() -> anyhow::Result<()> {
        use Note::*;

        let c_maj = chord([C4, E4, G4]);
        let f_maj = chord([F4, A4, C5]);
        let g_maj = chord([G4, B4, D5]);

        assert_eq!([chord([C4, F4, A4])], f_maj.lead_to(&c_maj)?.as_slice());
        assert_eq!([chord([B3, D4, G4])], g_maj.lead_to(&c_maj)?.as_slice());

        assert_eq!([chord([E4, G4, C5])], c_maj.lead_to(&f_maj)?.as_slice());
        assert_eq!(
            [chord([D4, G4, B4]), chord([G4, B4, D5])],
            g_maj.lead_to(&f_maj)?.as_slice()
        );

        Ok(())
    }

    fn chord<const N: usize>(notes: [Note; N]) -> Chord {
        Chord::try_from(notes.into_iter().collect::<BTreeSet<_>>()).unwrap()
    }
}
