# 👂 `mimi` 

> A no-frills, MIDI-based, command line ear trainer

Currently the available exercises are 

- `chord`: chord identification.
- `degree`: degree identification.
- `diad`: harmonic interval (AKA "diad") identification.

## Usage

Execute `cargo run` to start the training session.

Each exercise goes like this:

1. The program plays a chord progression to set the tonality (default: I-IV-V-I for major tonality)
2. The programs plays the question chord and indicates how many notes there are in the chord
3. You must play the answer chord using a MIDI input device (🎹)
4. If the wrong chord is played, go back to (2). Any combination of 3 or 4 notes, as indicated in (2), is interpreted as an answer.
5. The program displays the answer in a key relative format: you get the *degree* of the chord root and the intervals that the rest of the notes form with respect to the root.
6. Optionally, the "key" (tonal center) changes for the next exercises (default: 5 exercises per key)
7. Go back to (1)

The session will automatically end once the "round time" is completed (default: 15 minutes).

️
⚠️️ This programs outputs MIDI so additional software is required to turn the MIDI into actual sound. As annoying as "no batteries included" is, the upside is that you can use this program with any virtual instrument and train with any sound you wish.

## Configuration

As less time writing code means more time training the ear, this program has no runtime configuration but it's configurable via the `src/config.rs` file: simply modify the file and re-compile / re-run the program.

At the very least, you'll want to change the input device (`MIDI_INPUT_NAME_SUBSTRING`) as the default value is hard-coded to the controller I have.

## OS support

This program has only been tested on Linux but *should* work on other OSes. However, you'll likely need to separately set up a loopback MIDI device to bridge the output of `mimi` to a virtual instrument. Instructions on how to do that are out of scope for this document.

## Self-promotion

This GUI-less program pairs nicely with this [web-based piano visualization of MIDI input](https://github.com/japaric/pia-s)
