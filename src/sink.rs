use anyhow::{bail, ensure};
use midir::{ConnectError, MidiOutput, MidiOutputConnection};
use wmidi::{Channel, MidiMessage, Note, Velocity};

use crate::chord::Chord;
use crate::note_value::NoteValue;
use crate::{PKG_NAME, config};

pub struct Sink {
    conn: MidiOutputConnection,
}

impl Sink {
    pub fn open() -> anyhow::Result<Self> {
        let needle = config::MIDI_OUTPUT_NAME_SUBSTRING;
        let midi_out = MidiOutput::new(PKG_NAME)?;

        let ports = midi_out.ports();

        let mut found = None;
        for port in ports {
            let name = midi_out.port_name(&port)?;

            if name.contains(needle) {
                ensure!(
                    found.is_none(),
                    "found more than one output port whose name matches: {needle}",
                );

                found = Some(port);
            }
        }

        let Some(port) = found else {
            bail!("did not found an output whose name matches: {needle}",);
        };
        let conn = midi_out
            .connect(&port, PKG_NAME)
            .map_err(|e| ConnectError::new(e.kind(), ()))?;

        Ok(Self { conn })
    }

    pub fn play_note(&mut self, note: Note, value: NoteValue) -> anyhow::Result<()> {
        self.conn.send(&note_on(
            note,
            config::VELOCITY_NOTE,
            config::MIDI_OUTPUT_CHANNEL,
        ))?;

        value.rest();

        self.conn.send(&note_off(
            note,
            config::VELOCITY_NOTE,
            config::MIDI_OUTPUT_CHANNEL,
        ))?;

        Ok(())
    }

    pub fn play_notes(
        &mut self,
        notes: impl IntoIterator<Item = (Option<Note>, NoteValue)>,
    ) -> anyhow::Result<()> {
        for (note, value) in notes {
            if let Some(note) = note {
                self.play_note(note, value)?;
            } else {
                value.rest()
            }
        }

        Ok(())
    }

    pub fn play_progression<'a>(
        &mut self,
        chords: impl IntoIterator<Item = &'a Chord>,
    ) -> anyhow::Result<()> {
        for chord in chords {
            self.play_chord(chord, NoteValue::Whole)?;
        }
        Ok(())
    }

    pub fn play_chord(&mut self, chord: &Chord, value: NoteValue) -> anyhow::Result<()> {
        let channel = config::MIDI_OUTPUT_CHANNEL;
        let velocity = Velocity::from_u8_lossy(
            u8::from(config::VELOCITY_NOTE)
                - config::VELOCITY_CHORD_DAMPEN_FACTOR * (chord.len() as u8 - 1),
        );
        for note in chord.notes() {
            self.conn.send(&note_on(note, velocity, channel))?;
        }

        value.rest();

        for note in chord.notes() {
            self.conn.send(&note_off(note, velocity, channel))?;
        }

        Ok(())
    }
}

fn note_off(note: Note, velocity: Velocity, channel: Channel) -> [u8; 3] {
    let mut buf = [0; 3];
    let written = MidiMessage::NoteOff(channel, note, velocity)
        .copy_to_slice(&mut buf)
        .unwrap();
    assert_eq!(3, written);
    buf
}

fn note_on(note: Note, velocity: Velocity, channel: Channel) -> [u8; 3] {
    let mut buf = [0; 3];
    let written = MidiMessage::NoteOn(channel, note, velocity)
        .copy_to_slice(&mut buf)
        .unwrap();
    assert_eq!(3, written);
    buf
}
