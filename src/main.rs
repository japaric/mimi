use std::{array, env};

use anyhow::bail;

mod chord;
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
mod template;

const PKG_NAME: &str = env!("CARGO_PKG_NAME");

fn main() -> anyhow::Result<()> {
    let mut args = env::args().skip(1);
    let [Some(arg), None] = array::from_fn(|_| args.next()) else {
        bail!("expected exactly one argument")
    };

    match &arg[..] {
        "chord" => exercise::identify_chord(),
        "degree" => exercise::identify_degree(),
        "diad" => exercise::identify_diad(),
        "progression" => exercise::identify_progression(),
        "--help" | "-h" => {
            println!("mimi [chord|degree|diad|progression]");
            Ok(())
        }
        _ => {
            bail!("exercise must be one of: chord; degree; diad; progression")
        }
    }
}
