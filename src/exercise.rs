use std::io;
use std::time::Instant;

use crossterm::cursor::MoveTo;
use crossterm::execute;
use crossterm::style::Print;
use crossterm::terminal::{Clear, ClearType};
use rand::Rng as _;
use rand::distr::Uniform;
use rand::rngs::ThreadRng;
use rand::seq::{IteratorRandom as _, SliceRandom};
use wmidi::Note;

use crate::chord::Chord;
use crate::config;
use crate::degree::Degree;
use crate::interval::{Direction, Interval};
use crate::note_ext::NoteExt as _;
use crate::note_name::NoteName;
use crate::note_value::NoteValue;
use crate::scale::Scale;
use crate::sink::Sink;
use crate::source::{Source, SourceEvent};
use crate::template::{ChordTemplate, DiadTemplate};

pub fn identify_degree() -> anyhow::Result<()> {
    let mut sink = Sink::open()?;
    let mut source = Source::open()?;

    let mut stdout = io::stdout();

    let rng = &mut rand::rng();

    let start = Instant::now();
    let mut total_count = 1;
    let uniform = Uniform::new(0, NoteName::CIRCLE_OF_FIFTHS.len()).unwrap();
    let skip = rng.sample(uniform);
    let tonics = NoteName::CIRCLE_OF_FIFTHS
        .iter()
        .copied()
        .cycle()
        .skip(skip);
    let mut degrees = shuffled_degrees(rng);
    let mut last = None::<(Degree, Note)>;
    'next_tonic: for tonic in tonics {
        let scale = Scale::new(tonic);

        if let Some((_degree, note)) = &last
            && !Degree::IONIAN.contains(&scale.name2degree(note.name()))
        {
            continue 'next_tonic;
        }

        let mut exercise_index = 0;
        loop {
            let answer_degree = if let Some(degree) = degrees.next() {
                degree
            } else {
                degrees = shuffled_degrees(rng);
                degrees.next().unwrap()
            };

            let answer_note = if let Some((_, last)) = last {
                let octave = last.octave();
                let candidate_name = scale.degree2name(answer_degree);
                let candidate = candidate_name.octave(octave).unwrap();

                let distance = last.distance(candidate);
                let abs_distance = distance.abs();
                if abs_distance > 6 && abs_distance != 12 {
                    if distance > 0 {
                        if octave == *config::ALLOWED_OCTAVES.start() {
                            candidate
                        } else {
                            candidate_name.octave(octave - 1).unwrap()
                        }
                    } else if octave == *config::ALLOWED_OCTAVES.end() {
                        candidate
                    } else {
                        candidate_name.octave(octave + 1).unwrap()
                    }
                } else {
                    candidate
                }
            } else {
                let uniform = Uniform::try_from(config::ALLOWED_OCTAVES).unwrap();
                let octave = rng.sample(uniform);

                scale.degree2name(answer_degree).octave(octave).unwrap()
            };

            if start.elapsed() > config::ROUND_TIME {
                execute!(
                    stdout,
                    Clear(ClearType::All),
                    MoveTo(0, 0),
                    Print(format!("#{total_count}")),
                    MoveTo(0, 1),
                )?;

                break 'next_tonic;
            }

            execute!(
                stdout,
                Clear(ClearType::All),
                MoveTo(0, 0),
                Print(format!("#{total_count}")),
                MoveTo(0, 1),
                Print(format!("key: {tonic}")),
                MoveTo(0, 2),
                Print("playing cadence.."),
                MoveTo(0, 3),
            )?;

            let progression = cadence(scale, rng);
            sink.play_progression(&progression)?;
            NoteValue::Half.rest();

            execute!(stdout, Print("Q"), MoveTo(0, 4),)?;

            sink.play_note(answer_note, NoteValue::Whole)?;

            source.clear()?;

            loop {
                let event = source.next()?;

                if let SourceEvent::Note(note) = event {
                    if note == answer_note {
                        execute!(
                            stdout,
                            Print(format!("A: {}", answer_degree,)),
                            MoveTo(0, 5)
                        )?;

                        break;
                    } else {
                        NoteValue::Half.rest();
                        sink.play_note(answer_note, NoteValue::Whole)?;
                    }
                }
            }

            let half = NoteValue::Half;
            half.rest();

            let notes = resolve(answer_degree, answer_note);
            sink.play_notes(notes.into_iter().map(|(note, value)| (Some(note), value)))?;
            half.rest();

            last = Some((answer_degree, answer_note));
            total_count += 1;
            exercise_index += 1;

            if exercise_index >= config::NUM_EXERCISES_PER_KEY {
                continue 'next_tonic;
            }
        }
    }
    Ok(())
}

pub fn identify_diad() -> anyhow::Result<()> {
    let mut sink = Sink::open()?;
    let mut source = Source::open()?;

    let mut stdout = io::stdout();

    let rng = &mut rand::rng();

    let start = Instant::now();
    let mut total_count = 1;
    let uniform = Uniform::new(0, NoteName::CIRCLE_OF_FIFTHS.len()).unwrap();
    let skip = rng.sample(uniform);
    let tonics = NoteName::CIRCLE_OF_FIFTHS
        .iter()
        .copied()
        .cycle()
        .skip(skip);
    let mut diads = shuffled_diads(rng);
    let mut last = None::<(Note, Chord)>;
    'next_tonic: for tonic in tonics {
        let scale = Scale::new(tonic);

        if let Some((_root, chord)) = &last
            && !chord
                .notes()
                .all(|note| Degree::IONIAN.contains(&scale.name2degree(note.name())))
        {
            continue 'next_tonic;
        }

        let mut exercise_index = 0;
        'next_question: loop {
            let template = if let Some(template) = diads.next() {
                template
            } else {
                diads = shuffled_diads(rng);
                diads.next().unwrap()
            };

            let root = if let Some((last, _)) = last {
                let octave = last.octave();
                let candidate_name = scale.degree2name(template.root);
                let candidate = candidate_name.octave(octave).unwrap();

                let distance = last.distance(candidate);
                let abs_distance = distance.abs();
                if abs_distance > 6 && abs_distance != 12 {
                    if distance > 0 {
                        if octave == *config::ALLOWED_OCTAVES.start() {
                            candidate
                        } else {
                            candidate_name.octave(octave - 1).unwrap()
                        }
                    } else if octave == *config::ALLOWED_OCTAVES.end() {
                        candidate
                    } else {
                        candidate_name.octave(octave + 1).unwrap()
                    }
                } else {
                    candidate
                }
            } else {
                let uniform = Uniform::try_from(config::ALLOWED_OCTAVES).unwrap();
                let octave = rng.sample(uniform);

                scale.degree2name(template.root).octave(octave).unwrap()
            };

            let answer_diad = template.build_on(scale, root.octave()).unwrap();

            let mut prev_note = answer_diad.lowest();
            for note in answer_diad.notes().skip(1) {
                let distance = prev_note.distance(note);

                if let Ok(interval) = Interval::try_from(u8::try_from(distance).unwrap())
                    && below_low_interval_limit(prev_note, interval)
                {
                    continue 'next_question;
                }

                prev_note = note;
            }

            if start.elapsed() > config::ROUND_TIME {
                execute!(
                    stdout,
                    Clear(ClearType::All),
                    MoveTo(0, 0),
                    Print(format!("#{total_count}")),
                    MoveTo(0, 1),
                )?;

                break 'next_tonic;
            }

            execute!(
                stdout,
                Clear(ClearType::All),
                MoveTo(0, 0),
                Print(format!("#{total_count}")),
                MoveTo(0, 1),
                Print(format!("key: {tonic}")),
                MoveTo(0, 2),
                Print("playing cadence.."),
                MoveTo(0, 3),
            )?;

            let progression = cadence(scale, rng);
            sink.play_progression(&progression)?;
            NoteValue::Half.rest();

            execute!(stdout, Print("Q"), MoveTo(0, 4),)?;

            sink.play_chord(&answer_diad, NoteValue::Whole)?;

            source.clear()?;

            loop {
                let event = source.next()?;

                if let SourceEvent::Chord(chord) = event {
                    if chord.len() != answer_diad.len() {
                        continue;
                    }

                    if chord == answer_diad {
                        execute!(
                            stdout,
                            Print(format!(
                                "A: {} {}{:?}",
                                template.root,
                                Direction::Ascending,
                                template.interval
                            )),
                            MoveTo(0, 5)
                        )?;

                        break;
                    } else {
                        NoteValue::Half.rest();
                        sink.play_chord(&answer_diad, NoteValue::Whole)?;
                    }
                }
            }

            let half = NoteValue::Half;
            half.rest();

            let other = root
                .step(template.interval.half_steps(Direction::Ascending))
                .unwrap();
            let notes = vec![(Some(root), half), (Some(other), half), (None, half)];

            sink.play_notes(notes)?;

            sink.play_chord(&answer_diad, NoteValue::Whole)?;
            half.rest();

            last = Some((root, answer_diad));
            total_count += 1;
            exercise_index += 1;

            if exercise_index >= config::NUM_EXERCISES_PER_KEY {
                continue 'next_tonic;
            }
        }
    }

    Ok(())
}

pub fn identify_chord() -> anyhow::Result<()> {
    let mut sink = Sink::open()?;
    let mut source = Source::open()?;

    let mut stdout = io::stdout();

    let rng = &mut rand::rng();

    let start = Instant::now();
    let mut total_count = 1;
    let uniform = Uniform::new(0, NoteName::CIRCLE_OF_FIFTHS.len()).unwrap();
    let skip = rng.sample(uniform);
    let tonics = NoteName::CIRCLE_OF_FIFTHS
        .iter()
        .copied()
        .cycle()
        .skip(skip);
    let mut chords = shuffled_chords(rng);
    let mut last = None::<(Note, Chord)>;
    'next_tonic: for tonic in tonics {
        let scale = Scale::new(tonic);

        if let Some((_root, chord)) = &last
            && !chord
                .notes()
                .all(|note| Degree::IONIAN.contains(&scale.name2degree(note.name())))
        {
            continue 'next_tonic;
        }

        let mut exercise_index = 0;
        'next_question: loop {
            let template = if let Some(template) = chords.next() {
                template
            } else {
                chords = shuffled_chords(rng);
                chords.next().unwrap()
            };

            let root = if let Some((last, _)) = last {
                let octave = last.octave();
                let candidate_name = scale.degree2name(template.root);
                let candidate = candidate_name.octave(octave).unwrap();

                let distance = last.distance(candidate);
                let abs_distance = distance.abs();
                if abs_distance > 6 && abs_distance != 12 {
                    if distance > 0 {
                        if octave == *config::ALLOWED_OCTAVES.start() {
                            candidate
                        } else {
                            candidate_name.octave(octave - 1).unwrap()
                        }
                    } else if octave == *config::ALLOWED_OCTAVES.end() {
                        candidate
                    } else {
                        candidate_name.octave(octave + 1).unwrap()
                    }
                } else {
                    candidate
                }
            } else {
                let uniform = Uniform::try_from(config::ALLOWED_OCTAVES).unwrap();
                let octave = rng.sample(uniform);

                scale.degree2name(template.root).octave(octave).unwrap()
            };

            let answer_chord = template.build_on(scale, root.octave()).unwrap();

            let mut prev_note = answer_chord.lowest();
            for note in answer_chord.notes().skip(1) {
                let distance = prev_note.distance(note);

                if let Ok(interval) = Interval::try_from(u8::try_from(distance).unwrap())
                    && below_low_interval_limit(prev_note, interval)
                {
                    continue 'next_question;
                }

                prev_note = note;
            }

            if start.elapsed() > config::ROUND_TIME {
                execute!(
                    stdout,
                    Clear(ClearType::All),
                    MoveTo(0, 0),
                    Print(format!("#{total_count}")),
                    MoveTo(0, 1),
                )?;

                break 'next_tonic;
            }

            execute!(
                stdout,
                Clear(ClearType::All),
                MoveTo(0, 0),
                Print(format!("#{total_count}")),
                MoveTo(0, 1),
                Print(format!("key: {tonic}")),
                MoveTo(0, 2),
                Print("playing cadence.."),
                MoveTo(0, 3),
            )?;

            let progression = cadence(scale, rng);
            sink.play_progression(&progression)?;
            NoteValue::Half.rest();

            execute!(
                stdout,
                Print(format!("Q: {} notes", answer_chord.len())),
                MoveTo(0, 4),
            )?;

            sink.play_chord(&answer_chord, NoteValue::Whole)?;

            source.clear()?;

            loop {
                let event = source.next()?;

                if let SourceEvent::Chord(chord) = event {
                    if chord.len() != answer_chord.len() {
                        continue;
                    }

                    if chord == answer_chord {
                        execute!(
                            stdout,
                            Print(format!(
                                "A: {} {}",
                                template.root,
                                template
                                    .intervals
                                    .iter()
                                    .map(|(direction, interval)| format!("{direction}{interval:?}"))
                                    .collect::<Vec<_>>()
                                    .join(" ")
                            )),
                            MoveTo(0, 5)
                        )?;

                        break;
                    } else {
                        NoteValue::Half.rest();
                        sink.play_chord(&answer_chord, NoteValue::Whole)?;
                    }
                }
            }

            let half = NoteValue::Half;
            half.rest();

            let mut notes = vec![];
            for (direction, interval) in template.intervals {
                notes.push((Some(root), half));
                let note = root.step(interval.half_steps(*direction)).unwrap();
                notes.push((Some(note), half));
                notes.push((None, half));
            }

            sink.play_notes(notes)?;

            sink.play_chord(&answer_chord, NoteValue::Whole)?;
            half.rest();

            last = Some((root, answer_chord));
            total_count += 1;
            exercise_index += 1;

            if exercise_index >= config::NUM_EXERCISES_PER_KEY {
                continue 'next_tonic;
            }
        }
    }

    Ok(())
}

fn shuffled_degrees(rng: &mut ThreadRng) -> impl Iterator<Item = Degree> + 'static {
    let mut degrees = Degree::IONIAN.to_vec();
    degrees.shuffle(rng);
    degrees.into_iter()
}

fn shuffled_diads(rng: &mut ThreadRng) -> impl Iterator<Item = DiadTemplate> + 'static {
    let mut diads = config::question_diads();
    diads.shuffle(rng);
    diads.into_iter()
}

fn shuffled_chords(rng: &mut ThreadRng) -> impl Iterator<Item = ChordTemplate> + 'static {
    let mut chords = config::question_chords();
    chords.shuffle(rng);
    chords.into_iter()
}

fn below_low_interval_limit(lower: Note, interval: Interval) -> bool {
    use Interval::*;

    match interval {
        // unlimited
        P0 | P8 => false,

        m2 => lower < Note::E3,
        M2 => lower < Note::Eb3,
        m3 => lower < Note::C3,
        M3 => lower < Note::Bb2,
        P4 => lower < Note::Bb2,
        TT => lower < Note::Bb2,
        P5 => lower < Note::Bb1,
        m6 => lower < Note::G2,
        M6 => lower < Note::F2,
        m7 => lower < Note::F2,
        M7 => lower < Note::F2,
        m9 => lower < Note::E2,
        M9 => lower < Note::Eb2,
        m10 => lower < Note::C2,
        M10 => lower < Note::Bb1,
    }
}

fn cadence(scale: Scale, rng: &mut ThreadRng) -> Vec<Chord> {
    // placing the notes this high avoids having to think about the Low-Interval Limit
    const MIN_OCTAVE: i8 = 4;

    let mut chords = vec![];

    let mut last = None;
    for template in config::KEY_CADENCE {
        // we'll invert-up and then transpose so the first note can start below MIN_OCTAVE
        let starting_octave = MIN_OCTAVE - 1;
        let mut chord = template.build_on(scale, starting_octave).unwrap();

        let inversions = (0..chord.len()).choose(rng).unwrap();
        for _ in 0..inversions {
            chord.invert_up().unwrap();
        }

        if let Some(last) = last {
            let mut candidates = chord.lead_to(&last).unwrap();
            candidates.shuffle(rng);
            chord = candidates.pop().unwrap();
        } else {
            while chord.lowest().octave() < MIN_OCTAVE {
                let octave_up = Interval::P8.half_steps(Direction::Ascending);
                chord.transpose(octave_up).unwrap();
            }
        }

        last = Some(chord.clone());

        chords.push(chord);
    }

    chords
}

fn resolve(degree: Degree, note: Note) -> Vec<(Note, NoteValue)> {
    use NoteValue::*;

    match degree {
        Degree::One => vec![(note, Whole)],
        Degree::Two => vec![(note, Half), (note.step(-2).unwrap(), Whole)],
        Degree::Three => vec![
            (note, Half),
            (note.step(-2).unwrap(), Half),
            (note.step(-4).unwrap(), Whole),
        ],
        Degree::Four => vec![
            (note, Half),
            (note.step(-1).unwrap(), Half),
            (note.step(-3).unwrap(), Half),
            (note.step(-5).unwrap(), Whole),
        ],
        Degree::Five => vec![
            (note, Half),
            (note.step(2).unwrap(), Half),
            (note.step(4).unwrap(), Half),
            (note.step(5).unwrap(), Whole),
        ],
        Degree::Six => vec![
            (note, Half),
            (note.step(2).unwrap(), Half),
            (note.step(3).unwrap(), Whole),
        ],
        Degree::Seven => vec![(note, Half), (note.step(1).unwrap(), Whole)],

        Degree::FlatTwo
        | Degree::FlatThree
        | Degree::SharpFour
        | Degree::FlatSix
        | Degree::FlatSeven => unimplemented!(),
    }
}
