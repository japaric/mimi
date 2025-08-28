use wmidi::Note;

use crate::note_name::NoteName;

pub trait NoteExt {
    fn distance(&self, to: Self) -> i8;
    fn name(&self) -> NoteName;
    fn octave(&self) -> i8;
}

impl NoteExt for Note {
    fn name(&self) -> NoteName {
        NoteName::from_u8_lossy(*self as u8)
    }

    fn octave(&self) -> i8 {
        (*self as i8) / 12 - 1
    }

    fn distance(&self, to: Self) -> i8 {
        to as i8 - *self as i8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(NoteName::C, Note::C4.name());
        assert_eq!(4, Note::C4.octave());
        assert_eq!(4, Note::C4.distance(Note::E4));
        assert_eq!(-5, Note::C4.distance(Note::G3));
    }
}
