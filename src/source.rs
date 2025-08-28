use std::collections::BTreeSet;
use std::sync::mpsc;
use std::sync::mpsc::{Receiver, Sender};

use anyhow::{bail, ensure};
use midir::{ConnectError, MidiInput, MidiInputConnection};
use wmidi::{MidiMessage, Note};

use crate::PKG_NAME;
use crate::chord::Chord;
use crate::config::{MIDI_INPUT_CHANNEL, MIDI_INPUT_NAME_SUBSTRING};

pub enum SourceEvent {
    Chord(Chord),
    #[allow(dead_code)]
    Note(Note),
}

pub struct Source {
    _conn: MidiInputConnection<State>,
    receiver: Receiver<SourceEvent>,
}

impl Source {
    pub fn open() -> anyhow::Result<Self> {
        let midi_in = MidiInput::new(PKG_NAME)?;

        let ports = midi_in.ports();

        let mut found = None;
        for port in ports {
            let name = midi_in.port_name(&port)?;

            if name.contains(MIDI_INPUT_NAME_SUBSTRING) {
                ensure!(
                    found.is_none(),
                    "found more than one input port whose name matches: {}",
                    MIDI_INPUT_NAME_SUBSTRING
                );

                found = Some(port);
            }
        }

        let Some(port) = found else {
            bail!(
                "did not found an input whose name matches: {}",
                MIDI_INPUT_NAME_SUBSTRING
            );
        };
        let (state, receiver) = State::new();
        let conn = midi_in
            .connect(&port, PKG_NAME, callback, state)
            .map_err(|e| ConnectError::new(e.kind(), ()))?;

        Ok(Self {
            _conn: conn,
            receiver,
        })
    }

    pub fn next(&mut self) -> anyhow::Result<SourceEvent> {
        Ok(self.receiver.recv()?)
    }

    pub fn clear(&mut self) -> anyhow::Result<()> {
        loop {
            match self.receiver.try_recv() {
                Ok(_) => continue,
                Err(e) => match e {
                    mpsc::TryRecvError::Empty => break,
                    mpsc::TryRecvError::Disconnected => return Err(e.into()),
                },
            }
        }

        Ok(())
    }
}

fn callback(_timestamp: u64, data: &[u8], state: &mut State) {
    if let Ok(message) = MidiMessage::from_bytes(data) {
        match message {
            MidiMessage::NoteOff(channel, note, _) if channel == MIDI_INPUT_CHANNEL => {
                state.off(note)
            }
            MidiMessage::NoteOn(channel, note, _) if channel == MIDI_INPUT_CHANNEL => {
                state.on(note)
            }
            MidiMessage::Reset => state.reset(),
            _ => {}
        }
    }
}

struct State {
    sender: Sender<SourceEvent>,
    held: BTreeSet<Note>,
}

impl State {
    fn new() -> (Self, Receiver<SourceEvent>) {
        let (sender, receiver) = mpsc::channel();

        (
            Self {
                sender,
                held: BTreeSet::new(),
            },
            receiver,
        )
    }

    fn on(&mut self, note: Note) {
        if self.held.is_empty() {
            self.sender.send(SourceEvent::Note(note)).unwrap();
        }

        self.held.insert(note);

        let mut notes = self.held.iter().copied();

        let (Some(first), Some(second)) = (notes.next(), notes.next()) else {
            return;
        };

        let mut chord = Chord::new(first, second).unwrap();
        for note in notes {
            chord.add(note);
        }

        self.sender.send(SourceEvent::Chord(chord)).unwrap();
    }

    fn off(&mut self, note: Note) {
        self.held.remove(&note);
    }

    fn reset(&mut self) {
        self.held.clear()
    }
}
