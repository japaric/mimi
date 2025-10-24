use core::time::Duration;
use std::ops::RangeInclusive;

use wmidi::{Channel, U7};

use crate::degree::Degree;
use crate::interval::{Direction, Interval};
use crate::template::{ChordTemplate, DiadTemplate};

pub const ROUND_TIME: Duration = Duration::new(15 * MINUTES, 0);
pub const NUM_EXERCISES_PER_KEY: usize = 5;

// # Playback
pub const TEMPO: u32 = 110; // beats per minute
pub const VELOCITY_NOTE: U7 = U7::from_u8_lossy(64);
pub const VELOCITY_CHORD_DAMPEN_FACTOR: u8 = 4;

// "MIDI Through" is the default loopback MIDI device on Linux
pub const MIDI_OUTPUT_NAME_SUBSTRING: &str = "Through";
pub const MIDI_OUTPUT_CHANNEL: Channel = Channel::Ch2;

// # Input
pub const MIDI_INPUT_NAME_SUBSTRING: &str = "GX61 MIDI1";
pub const MIDI_INPUT_CHANNEL: Channel = Channel::Ch1;

// # Exercise
pub const ALLOWED_OCTAVES: RangeInclusive<i8> = 3..=5;
pub const KEY_CADENCE: &[ChordTemplate] = &[
    ChordTemplate::major_triad(Degree::One),
    ChordTemplate::major_triad(Degree::Four),
    ChordTemplate::major_triad(Degree::Five),
    ChordTemplate::major_triad(Degree::One),
];

pub fn question_chords() -> Vec<ChordTemplate> {
    use Degree::*;
    use Direction::*;
    use Interval::*;

    let mut chords = Vec::new();

    // # Diatonic (to major scale)

    // ## Triads

    // ### Major
    for root in [One, Four, Five] {
        chords.push(ChordTemplate::major_triad(root));

        // inversions
        let first = &[(Descending, m6), (Descending, P4)];
        let second = &[(Ascending, M3), (Descending, P4)];

        for intervals in [first, second] {
            chords.push(ChordTemplate { root, intervals });
        }
    }

    // ### Minor
    for root in [Two, Three, Six] {
        let intervals = &[(Ascending, m3), (Ascending, P5)];
        chords.push(ChordTemplate { root, intervals });

        // inversions
        let first = &[(Descending, M6), (Descending, P4)];
        let second = &[(Ascending, m3), (Descending, P4)];

        for intervals in [first, second] {
            chords.push(ChordTemplate { root, intervals });
        }
    }

    // ### Diminished
    {
        let root = Seven;
        let intervals = &[(Ascending, m3), (Ascending, TT)];
        chords.push(ChordTemplate { root, intervals });

        let first = &[(Descending, M6), (Descending, TT)];
        let second = &[(Ascending, m3), (Descending, TT)];

        for intervals in [first, second] {
            chords.push(ChordTemplate { root, intervals });
        }
    }

    // ## Suspended chords

    // ### sus2
    for root in [One, Two, Four, Five, Six] {
        let intervals = &[(Ascending, M2), (Ascending, P5)];

        chords.push(ChordTemplate { root, intervals });
    }

    // ### sus4
    for root in [One, Two, Three, Five, Six] {
        let intervals = &[(Ascending, P4), (Ascending, P5)];

        chords.push(ChordTemplate { root, intervals });
    }

    // ### Quartal harmony
    for root in [Two, Three, Five, Six, Seven] {
        let intervals = &[(Ascending, P4), (Ascending, m7)];

        chords.push(ChordTemplate { root, intervals });
    }

    // ### Quintal harmony
    for root in [One, Two, Four, Five, Six] {
        let intervals = &[(Ascending, P5), (Ascending, M9)];

        chords.push(ChordTemplate { root, intervals });
    }

    // ## Seventh chords

    // ### Major seventh
    for root in [One, Four] {
        let intervals = &[(Ascending, M3), (Ascending, P5), (Ascending, M7)];

        chords.push(ChordTemplate { root, intervals });

        // inversions
        let first = &[(Descending, m6), (Descending, P4), (Descending, m2)];
        let second = &[(Ascending, M3), (Descending, P4), (Descending, m2)];
        let third = &[(Ascending, M3), (Ascending, P5), (Descending, m2)];

        for intervals in [first, second, third] {
            chords.push(ChordTemplate { root, intervals });
        }
    }

    // ### Minor seventh
    for root in [Two, Three, Six] {
        let intervals = &[(Ascending, m3), (Ascending, P5), (Ascending, m7)];

        chords.push(ChordTemplate { root, intervals });

        // inversions
        let first = &[(Descending, M6), (Descending, P4), (Descending, M2)];
        let second = &[(Ascending, m3), (Descending, P4), (Descending, M2)];
        let third = &[(Ascending, m3), (Ascending, P5), (Descending, M2)];

        for intervals in [first, second, third] {
            chords.push(ChordTemplate { root, intervals });
        }
    }

    // ### (Dominant) seventh
    {
        let root = Five;
        let intervals = &[(Ascending, M3), (Ascending, P5), (Ascending, m7)];

        chords.push(ChordTemplate { root, intervals });

        // inversions
        let first = &[(Descending, m6), (Descending, P4), (Descending, M2)];
        let second = &[(Ascending, M3), (Descending, P4), (Descending, M2)];
        let third = &[(Ascending, M3), (Ascending, P5), (Descending, M2)];

        for intervals in [first, second, third] {
            chords.push(ChordTemplate { root, intervals });
        }
    }

    // ### Half-diminished seventh (AKA minor seventh flat five)
    {
        let root = Seven;
        let intervals = &[(Ascending, m3), (Ascending, TT), (Ascending, m7)];

        chords.push(ChordTemplate { root, intervals });

        // inversions
        let first = &[(Descending, M6), (Descending, TT), (Descending, M2)];
        let second = &[(Ascending, m3), (Descending, TT), (Descending, M2)];
        let third = &[(Ascending, m3), (Ascending, TT), (Descending, M2)];

        for intervals in [first, second, third] {
            chords.push(ChordTemplate { root, intervals });
        }
    }

    // ### Sus-like

    // #### Major seventh, no five, third inversion
    for root in [One, Four] {
        let intervals = &[(Ascending, M3), (Descending, m2)];

        chords.push(ChordTemplate { root, intervals });
    }

    // ### Minor seventh, no five, third inversion
    for root in [Two, Three, Six] {
        let intervals = &[(Ascending, m3), (Descending, M2)];

        chords.push(ChordTemplate { root, intervals });
    }

    chords
}

pub fn question_diads() -> Vec<DiadTemplate> {
    use Degree::*;
    use Interval::*;

    // currently only intervals that are found in triads
    vec![
        DiadTemplate::new(One, M3),
        DiadTemplate::new(One, P4),
        DiadTemplate::new(One, P5),
        DiadTemplate::new(One, M6),
        DiadTemplate::new(Two, m3),
        DiadTemplate::new(Two, P4),
        DiadTemplate::new(Two, P5),
        DiadTemplate::new(Two, M6),
        DiadTemplate::new(Three, m3),
        DiadTemplate::new(Three, P4),
        DiadTemplate::new(Three, P5),
        DiadTemplate::new(Three, m6),
        DiadTemplate::new(Four, M3),
        DiadTemplate::new(Four, TT),
        DiadTemplate::new(Four, P5),
        DiadTemplate::new(Four, M6),
        DiadTemplate::new(Five, M3),
        DiadTemplate::new(Five, P4),
        DiadTemplate::new(Five, P5),
        DiadTemplate::new(Five, M6),
        DiadTemplate::new(Six, m3),
        DiadTemplate::new(Six, P4),
        DiadTemplate::new(Six, P5),
        DiadTemplate::new(Six, m6),
        DiadTemplate::new(Seven, m3),
        DiadTemplate::new(Seven, P4),
        DiadTemplate::new(Seven, TT),
        DiadTemplate::new(Seven, m6),
    ]
}

const MINUTES: u64 = 60;
