use core::fmt;

use anyhow::ensure;
use wmidi::Note;

#[derive(Clone, Copy, Debug)]
#[cfg_attr(test, derive(PartialEq))]
pub enum NoteName {
    C,
    Db,
    D,
    Eb,
    E,
    F,
    Gb,
    G,
    Ab,
    A,
    Bb,
    B,
}

impl NoteName {
    pub const CIRCLE_OF_FIFTHS: [Self; 12] = [
        Self::Gb,
        Self::Db,
        Self::Ab,
        Self::Eb,
        Self::Bb,
        Self::F,
        Self::C,
        Self::G,
        Self::D,
        Self::A,
        Self::E,
        Self::B,
    ];

    pub fn octave(&self, octave: i8) -> anyhow::Result<Note> {
        ensure!((-1..=9).contains(&octave), "MIDI note out of range");

        Ok((12 * (octave + 1) as u8 + (*self as u8)).try_into()?)
    }

    pub fn from_u8_lossy(value: u8) -> Self {
        use NoteName::*;

        match value % 12 {
            0 => C,
            1 => Db,
            2 => D,
            3 => Eb,
            4 => E,
            5 => F,
            6 => Gb,
            7 => G,
            8 => Ab,
            9 => A,
            10 => Bb,
            _ => B,
        }
    }
}

impl fmt::Display for NoteName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use NoteName::*;

        let s = match self {
            C => "C",
            Db => "D♭",
            D => "D",
            Eb => "E♭",
            E => "E",
            F => "F",
            Gb => "G♭",
            G => "G",
            Ab => "A♭",
            A => "A",
            Bb => "B♭",
            B => "B",
        };
        f.write_str(s)
    }
}
