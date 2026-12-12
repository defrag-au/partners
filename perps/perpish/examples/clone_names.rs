//! Print clone names: an invented Perpish name plus a four-hex clone label.
//!
//! ```sh
//! direnv exec . cargo run -p perpish --example clone_names -- --count 500 --seed 1
//! ```
//!
//! TSV on stdout; the summary goes to stderr.

use perpish::{CloneName, PerpishCloneBook};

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

    let mut book = PerpishCloneBook::new(seed);
    println!("name\tbase\tcode");
    for token in 0..count {
        let key = format!("token:{token}");
        let name = match book.name_for(&key) {
            Ok(name) => name,
            Err(error) => {
                eprintln!("failed at token {token}: {error}");
                std::process::exit(1);
            }
        };
        let CloneName { value, base, code } = name;
        println!("{value}\t{base}\t{code}");
    }

    let remaining = book.remaining();
    eprintln!("generated {count} invented clone names, {remaining} codes left");
}

fn usage(message: &str) -> ! {
    eprintln!("{message}");
    eprintln!("usage: clone_names [--count N] [--seed N]");
    std::process::exit(2);
}
