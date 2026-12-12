//! Print a Perpish name corpus from the language frames for a read-through.
//!
//! ```sh
//! direnv exec . cargo run -p perpish --example perpish_names -- --count 500 --seed 1
//! ```
//!
//! TSV on stdout; the summary goes to stderr so the output can be piped into a
//! spreadsheet without cleanup. These frames are all lexical, so `origin` is
//! always `lexical` here; `name_origins` is the token path's opaque share.

use std::collections::BTreeMap;

use perpish::{Name, NameBook, NameOrigin};

fn main() {
    let mut count = 500_usize;
    let mut seed = 1_u64;
    let mut args = std::env::args().skip(1);
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--count" => {
                let value = args
                    .next()
                    .unwrap_or_else(|| usage("--count needs a number"));
                count = value
                    .parse()
                    .unwrap_or_else(|_| usage("--count needs a number"));
            }
            "--seed" => {
                let value = args
                    .next()
                    .unwrap_or_else(|| usage("--seed needs a number"));
                seed = value
                    .parse()
                    .unwrap_or_else(|_| usage("--seed needs a number"));
            }
            other => usage(&format!("unknown argument `{other}`")),
        }
    }

    let mut book = NameBook::new(seed);
    let mut frames = BTreeMap::new();
    println!("name\tframe\torigin\tgloss");
    for token in 0..count {
        let key = format!("token:{token}");
        let name = match book.name_for(&key) {
            Ok(name) => name,
            Err(error) => {
                eprintln!("failed at token {token}: {error}");
                std::process::exit(1);
            }
        };
        let Name {
            value,
            frame,
            origin,
            gloss,
            ..
        } = name;
        let origin = match origin {
            NameOrigin::Lexical => "lexical",
            NameOrigin::Opaque => "opaque",
        };
        let gloss = gloss.as_deref().unwrap_or("-");
        *frames.entry(frame.clone()).or_insert(0) += 1;
        println!("{value}\t{frame}\t{origin}\t{gloss}");
    }

    let unique = book.len();
    eprintln!("generated {count} names, {unique} unique");
    for (frame, frame_count) in frames {
        eprintln!("  {frame}: {frame_count}");
    }
}

fn usage(message: &str) -> ! {
    eprintln!("{message}");
    eprintln!("usage: perpish_names [--count N] [--seed N]");
    std::process::exit(2);
}
