//! Print clone designations: a filing label, a role code and a serial.
//!
//! ```sh
//! direnv exec . cargo run -p perpish --example clone_designations -- --count 500 --seed 1
//! ```
//!
//! TSV on stdout; the summary goes to stderr.

use perpish::DesignationBook;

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

    let mut book = DesignationBook::new(seed);
    println!("name\tbase\trole\trole_name\tserial");
    for token in 0..count {
        let key = format!("token:{token}");
        let designation = match book.name_for(&key) {
            Ok(designation) => designation,
            Err(error) => {
                eprintln!("failed at token {token}: {error}");
                std::process::exit(1);
            }
        };
        let value = &designation.value;
        let base = &designation.base;
        let code = designation.role_code().unwrap_or("-");
        let role = designation.role_name().unwrap_or(perpish::UNFILED_ROLE);
        let serial = designation.serial.as_deref().unwrap_or("-");
        println!("{value}\t{base}\t{code}\t{role}\t{serial}");
    }

    let remaining = book.remaining();
    eprintln!("generated {count} designations, {remaining} serials left");
}

fn usage(message: &str) -> ! {
    eprintln!("{message}");
    eprintln!("usage: clone_designations [--count N] [--seed N]");
    std::process::exit(2);
}
