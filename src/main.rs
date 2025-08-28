mod chord;
mod chord_template;
mod config;
mod degree;
mod exercise;
mod interval;
mod note_ext;
mod note_name;
mod note_value;
mod scale;
mod sink;
mod source;

const PKG_NAME: &str = env!("CARGO_PKG_NAME");

fn main() -> anyhow::Result<()> {
    exercise::identify_chord()
}
