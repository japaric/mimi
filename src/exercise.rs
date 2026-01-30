use std::borrow::Cow;
use std::io;
use std::time::Instant;

use crossterm::cursor::{MoveTo, MoveToNextLine};
use crossterm::execute;
use crossterm::style::{Print, Stylize as _};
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
    run::<DegreeExercise>()
}

pub fn identify_diad() -> anyhow::Result<()> {
    run::<DiadExercise>()
}

pub fn identify_chord() -> anyhow::Result<()> {
    run::<ChordExercise>()
}

pub fn identify_progression() -> anyhow::Result<()> {
    run::<ProgressionExercise>()
}

struct ProgressionExercise {
    last_question: Option<(Vec<Chord>, Vec<ChordTemplate>)>,
    questions: Box<dyn Iterator<Item = Vec<ChordTemplate>>>,
    check_index: usize,
}

impl ProgressionExercise {
    fn shuffled_questions(rng: &mut ThreadRng) -> Box<dyn Iterator<Item = Vec<ChordTemplate>>> {
        let mut progressions = config::question_progressions();
        progressions.shuffle(rng);
        Box::new(progressions.into_iter())
    }
}

impl Exercise for ProgressionExercise {
    type Answer = Vec<(Degree, Chord)>;
    const PLAY_QUESTION_INSTEAD_OF_CADENCE: bool = true;

    fn check_response(&mut self, event: SourceEvent, chords: &Self::Answer) -> Outcome {
        let SourceEvent::Chord(chord) = event else {
            return Outcome::Ignore;
        };

        let current = &chords[self.check_index].1;

        if chord.len() != current.len() {
            Outcome::Ignore
        } else if chord == *current {
            self.check_index += 1;

            if self.check_index == chords.len() {
                Outcome::Correct
            } else {
                Outcome::Continue
            }
        } else {
            self.check_index = 0;
            Outcome::Incorrect
        }
    }

    fn format_partial_answer(&self, answer: &Self::Answer, scale: Scale) -> Option<String> {
        let (root, chord) = &answer[self.check_index - 1];
        Some(
            chord
                .notes()
                .map(|note| {
                    let degree = scale.name2degree(note.name());
                    if degree == *root {
                        root.to_string().reverse().to_string()
                    } else {
                        degree.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join(" "),
        )
    }

    fn format_answer(&self, answer: &Self::Answer, scale: Scale) -> String {
        self.format_partial_answer(answer, scale).unwrap()
    }

    fn format_question(answer: &Self::Answer) -> Cow<'static, str> {
        format!(
            ": {} notes",
            answer
                .iter()
                .map(|(_root, chord)| chord.len().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )
        .into()
    }

    fn new(rng: &mut ThreadRng) -> Self {
        Self {
            last_question: None,
            questions: Self::shuffled_questions(rng),
            check_index: 0,
        }
    }

    fn next_question(&mut self, rng: &mut ThreadRng, scale: Scale) -> Option<Self::Answer> {
        let template = if let Some(template) = self.questions.next() {
            template
        } else {
            self.questions = Self::shuffled_questions(rng);
            self.questions.next().unwrap()
        };

        let octaves = Uniform::try_from(config::ALLOWED_OCTAVES).unwrap();
        let octave = rng.sample(octaves);

        let mut chord_templates = template.iter();
        let first_template = chord_templates.next().unwrap();
        let first_root = first_template.root;
        let mut first = first_template.build_on(scale, octave).unwrap();

        let max_inversions = Uniform::try_from(0..first.len()).unwrap();
        let inversions = rng.sample(max_inversions);
        for _ in 0..inversions {
            first.invert_up().unwrap();
        }

        let mut chords = vec![(first_root, first)];

        for template in chord_templates {
            let mut candidates = template
                .build_on(scale, octave)
                .unwrap()
                .lead_to(&chords.last().unwrap().1)
                .unwrap();

            candidates.shuffle(rng);
            let next = candidates.pop().unwrap();
            chords.push((template.root, next));
        }

        while chords.iter().any(|(_root, chord)| {
            chord
                .notes()
                .any(|note| note.octave() < *config::ALLOWED_OCTAVES.start())
        }) {
            for (_root, chord) in &mut chords {
                chord.transpose(12).unwrap()
            }
        }

        while chords.iter().any(|(_root, chord)| {
            chord
                .notes()
                .any(|note| note.octave() > *config::ALLOWED_OCTAVES.start())
        }) {
            for (_root, chord) in &mut chords {
                chord.transpose(-12).unwrap()
            }
        }

        // transpose up if below the low interval limit
        while chords.iter().any(|(_root, chord)| {
            chord.notes().any(|lower| {
                chord.notes().any(|higher| {
                    let distance = lower.distance(higher);
                    if distance <= 0 {
                        false
                    } else {
                        let Ok(interval) = Interval::try_from(distance as u8) else {
                            return false;
                        };

                        below_low_interval_limit(lower, interval)
                    }
                })
            })
        }) {
            for (_root, chord) in &mut chords {
                chord.transpose(12).unwrap()
            }
        }

        self.last_question = Some((
            chords.iter().map(|(_root, chord)| chord).cloned().collect(),
            template,
        ));

        self.check_index = 0;
        Some(chords)
    }

    fn play_answer(answer: &Self::Answer, _scale: Scale, sink: &mut Sink) -> anyhow::Result<()> {
        for _ in 0..2 {
            Self::play_question(answer, sink)?;
        }
        NoteValue::Half.rest();
        Ok(())
    }

    fn play_question(answer: &Self::Answer, sink: &mut Sink) -> anyhow::Result<()> {
        for (_root, chord) in answer {
            sink.play_chord(chord, NoteValue::Whole)?;
        }

        Ok(())
    }

    fn scale_is_compatible_with_last_question(&self, scale: Scale) -> bool {
        let Some((chords, _template)) = &self.last_question else {
            return true;
        };

        chords[0]
            .notes()
            .all(|note| Degree::IONIAN.contains(&scale.name2degree(note.name())))
    }
}

struct ChordExercise {
    last_question: Option<(Note, Chord)>,
    questions: Box<dyn Iterator<Item = ChordTemplate>>,
}

impl ChordExercise {
    fn shuffled_questions(rng: &mut ThreadRng) -> Box<dyn Iterator<Item = ChordTemplate>> {
        let mut chords = config::question_chords();
        chords.shuffle(rng);
        Box::new(chords.into_iter())
    }
}

impl Exercise for ChordExercise {
    type Answer = Chord;

    fn check_response(&mut self, event: SourceEvent, answer: &Self::Answer) -> Outcome {
        let SourceEvent::Chord(chord) = event else {
            return Outcome::Ignore;
        };

        if chord.len() != answer.len() {
            Outcome::Ignore
        } else if chord == *answer {
            Outcome::Correct
        } else {
            Outcome::Incorrect
        }
    }

    fn format_answer(&self, answer: &Self::Answer, scale: Scale) -> String {
        answer
            .notes()
            .map(|note| scale.name2degree(note.name()).to_string())
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn format_question(answer: &Self::Answer) -> Cow<'static, str> {
        format!(": {} notes", answer.len()).into()
    }

    fn new(rng: &mut ThreadRng) -> Self {
        Self {
            last_question: None,
            questions: Self::shuffled_questions(rng),
        }
    }

    fn next_question(&mut self, rng: &mut ThreadRng, scale: Scale) -> Option<Self::Answer> {
        let template = if let Some(template) = self.questions.next() {
            template
        } else {
            self.questions = Self::shuffled_questions(rng);
            self.questions.next().unwrap()
        };

        let root = if let Some((last, _)) = self.last_question {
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
                return None;
            }

            prev_note = note;
        }

        self.last_question = Some((root, answer_chord.clone()));

        Some(answer_chord)
    }

    fn play_answer(answer: &Self::Answer, _scale: Scale, sink: &mut Sink) -> anyhow::Result<()> {
        let half = NoteValue::Half;

        let mut notes = vec![];
        for note in answer.notes() {
            notes.push((Some(note), NoteValue::Whole));
        }

        sink.play_notes(notes)?;

        sink.play_chord(answer, NoteValue::Whole)?;
        half.rest();

        Ok(())
    }

    fn play_question(answer: &Self::Answer, sink: &mut Sink) -> anyhow::Result<()> {
        sink.play_chord(answer, NoteValue::Whole)
    }

    fn scale_is_compatible_with_last_question(&self, scale: Scale) -> bool {
        let Some((_root, chord)) = &self.last_question else {
            return true;
        };

        chord
            .notes()
            .all(|note| Degree::IONIAN.contains(&scale.name2degree(note.name())))
    }
}

struct DiadExercise {
    last_question: Option<(Note, Chord)>,
    questions: Box<dyn Iterator<Item = DiadTemplate>>,
}

impl DiadExercise {
    fn shuffled_questions(rng: &mut ThreadRng) -> Box<dyn Iterator<Item = DiadTemplate>> {
        let mut diads = config::question_diads();
        diads.shuffle(rng);
        Box::new(diads.into_iter())
    }
}

impl Exercise for DiadExercise {
    type Answer = Chord;

    fn check_response(&mut self, event: SourceEvent, answer: &Self::Answer) -> Outcome {
        let SourceEvent::Chord(chord) = event else {
            return Outcome::Ignore;
        };

        if chord.len() != answer.len() {
            Outcome::Ignore
        } else if chord == *answer {
            Outcome::Correct
        } else {
            Outcome::Incorrect
        }
    }

    fn format_answer(&self, answer: &Self::Answer, scale: Scale) -> String {
        let half_steps = answer.lowest().distance(answer.highest());
        let interval = Interval::try_from(half_steps as u8).unwrap();
        format!(
            "{} {}{:?}",
            scale.name2degree(answer.lowest().name()),
            Direction::Ascending,
            interval
        )
    }

    fn format_question(_answer: &Self::Answer) -> Cow<'static, str> {
        "".into()
    }

    fn new(rng: &mut ThreadRng) -> Self {
        Self {
            last_question: None,
            questions: Self::shuffled_questions(rng),
        }
    }

    fn next_question(&mut self, rng: &mut ThreadRng, scale: Scale) -> Option<Self::Answer> {
        let template = if let Some(template) = self.questions.next() {
            template
        } else {
            self.questions = Self::shuffled_questions(rng);
            self.questions.next().unwrap()
        };

        let root = if let Some((last, _)) = self.last_question {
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
                return None;
            }

            prev_note = note;
        }

        self.last_question = Some((root, answer_diad.clone()));

        Some(answer_diad)
    }

    fn play_answer(answer: &Self::Answer, _scale: Scale, sink: &mut Sink) -> anyhow::Result<()> {
        let half = NoteValue::Half;

        let root = answer.lowest();
        let other = answer.highest();
        let notes = vec![(Some(root), half), (Some(other), half), (None, half)];

        sink.play_notes(notes)?;

        sink.play_chord(answer, NoteValue::Whole)?;
        half.rest();

        Ok(())
    }

    fn play_question(answer: &Self::Answer, sink: &mut Sink) -> anyhow::Result<()> {
        sink.play_chord(answer, NoteValue::Whole)
    }

    fn scale_is_compatible_with_last_question(&self, scale: Scale) -> bool {
        let Some((_root, chord)) = &self.last_question else {
            return true;
        };

        chord
            .notes()
            .all(|note| Degree::IONIAN.contains(&scale.name2degree(note.name())))
    }
}

struct DegreeExercise {
    last_question: Option<(Degree, Note)>,
    questions: Box<dyn Iterator<Item = Degree>>,
}

impl DegreeExercise {
    fn shuffled_questions(rng: &mut ThreadRng) -> Box<dyn Iterator<Item = Degree>> {
        let mut degrees = Degree::IONIAN.to_vec();
        degrees.shuffle(rng);
        Box::new(degrees.into_iter())
    }
}

impl Exercise for DegreeExercise {
    type Answer = Note;

    fn new(rng: &mut ThreadRng) -> Self {
        Self {
            last_question: None,
            questions: Self::shuffled_questions(rng),
        }
    }

    fn scale_is_compatible_with_last_question(&self, scale: Scale) -> bool {
        let Some((_degree, note)) = &self.last_question else {
            return true;
        };

        Degree::IONIAN.contains(&scale.name2degree(note.name()))
    }

    fn next_question(&mut self, rng: &mut ThreadRng, scale: Scale) -> Option<Self::Answer> {
        let answer_degree = if let Some(degree) = self.questions.next() {
            degree
        } else {
            self.questions = Self::shuffled_questions(rng);
            self.questions.next().unwrap()
        };

        let answer_note = if let Some((_, last)) = self.last_question {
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

        self.last_question = Some((answer_degree, answer_note));

        Some(answer_note)
    }

    fn format_question(_answer: &Self::Answer) -> Cow<'static, str> {
        "".into()
    }

    fn play_question(answer: &Self::Answer, sink: &mut Sink) -> anyhow::Result<()> {
        sink.play_note(*answer, NoteValue::Whole)
    }

    fn check_response(&mut self, event: SourceEvent, answer: &Self::Answer) -> Outcome {
        let SourceEvent::Note(note) = event else {
            return Outcome::Ignore;
        };

        if note == *answer {
            Outcome::Correct
        } else {
            Outcome::Incorrect
        }
    }

    fn format_answer(&self, answer: &Self::Answer, scale: Scale) -> String {
        scale.name2degree(answer.name()).to_string()
    }

    fn play_answer(
        answer_note: &Self::Answer,
        scale: Scale,
        sink: &mut Sink,
    ) -> anyhow::Result<()> {
        let half = NoteValue::Half;

        let answer_degree = scale.name2degree(answer_note.name());
        let notes = resolve(answer_degree, *answer_note);
        sink.play_notes(notes.into_iter().map(|(note, value)| (Some(note), value)))?;
        half.rest();

        Ok(())
    }
}

enum Outcome {
    Continue,
    Correct,
    Ignore,
    Incorrect,
}

trait Exercise {
    type Answer;
    const PLAY_QUESTION_INSTEAD_OF_CADENCE: bool = false;

    fn check_response(&mut self, event: SourceEvent, answer: &Self::Answer) -> Outcome;
    fn format_answer(&self, answer: &Self::Answer, scale: Scale) -> String;
    fn format_partial_answer(&self, _answer: &Self::Answer, _scale: Scale) -> Option<String> {
        None
    }
    fn format_question(answer: &Self::Answer) -> Cow<'static, str>;
    fn new(rng: &mut ThreadRng) -> Self;
    fn next_question(&mut self, rng: &mut ThreadRng, scale: Scale) -> Option<Self::Answer>;
    fn play_answer(answer: &Self::Answer, scale: Scale, sink: &mut Sink) -> anyhow::Result<()>;
    fn play_question(answer: &Self::Answer, sink: &mut Sink) -> anyhow::Result<()>;
    fn scale_is_compatible_with_last_question(&self, scale: Scale) -> bool;
}

fn run<T>() -> anyhow::Result<()>
where
    T: Exercise,
{
    let mut sink = Sink::open()?;
    let mut source = Source::open()?;

    let mut stdout = io::stdout();

    let rng = &mut rand::rng();

    let uniform = Uniform::new(0, NoteName::CIRCLE_OF_FIFTHS.len()).unwrap();
    let skip = rng.sample(uniform);
    let tonics = NoteName::CIRCLE_OF_FIFTHS
        .iter()
        .copied()
        .cycle()
        .skip(skip);

    let start = Instant::now();
    let mut total_count = 1;
    let mut exercise = T::new(rng);
    'next_tonic: for tonic in tonics {
        let scale = Scale::new(tonic);

        if !exercise.scale_is_compatible_with_last_question(scale) {
            continue;
        }

        let mut exercise_index = 0;
        loop {
            let Some(answer) = exercise.next_question(rng, scale) else {
                continue;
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
            )?;
            let mut current = 3;
            if T::PLAY_QUESTION_INSTEAD_OF_CADENCE {
                T::play_question(&answer, &mut sink)?;
            } else {
                execute!(stdout, Print("playing cadence.."), MoveTo(0, current),)?;
                current += 1;

                let progression = cadence(scale, rng);
                sink.play_progression(&progression)?;
                NoteValue::Half.rest();
            }

            execute!(
                stdout,
                Print("Q"),
                Print(T::format_question(&answer)),
                MoveTo(0, current),
            )?;

            T::play_question(&answer, &mut sink)?;

            loop {
                // discard events received during playback
                source.clear()?;
                let event = source.next()?;

                match exercise.check_response(event, &answer) {
                    Outcome::Correct => break,
                    Outcome::Ignore => {}
                    Outcome::Continue => {
                        if let Some(partial_answer) = exercise.format_partial_answer(&answer, scale)
                        {
                            execute!(stdout, Print(partial_answer), MoveToNextLine(1))?;
                        }
                    }
                    Outcome::Incorrect => {
                        execute!(stdout, MoveTo(0, current))?;
                        NoteValue::Half.rest();
                        T::play_question(&answer, &mut sink)?;
                    }
                }
            }

            execute!(stdout, Print(exercise.format_answer(&answer, scale)),)?;

            NoteValue::Whole.rest();

            T::play_answer(&answer, scale, &mut sink)?;

            total_count += 1;
            exercise_index += 1;

            if exercise_index >= config::NUM_EXERCISES_PER_KEY {
                continue 'next_tonic;
            }
        }
    }

    Ok(())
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
