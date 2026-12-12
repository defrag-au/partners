//! Read the relative-clause examples aloud.
//!
//! ```sh
//! direnv exec . cargo run -p perpish --example perpish_relatives
//! ```
//!
//! Each entry is the Perpish and the English; the Perpish is rendered through
//! the same module the collection uses, so a relative that does not parse fails
//! here rather than in the spec.

use perpish::{Case, Clause, Noun, Relative, Sentence, Tense, Verb};

fn main() {
    for (index, (sentence, english)) in sentences().iter().enumerate() {
        let rendered = sentence.render().unwrap_or_else(|error| {
            eprintln!("sentence {}: {error}", index + 1);
            std::process::exit(1);
        });
        println!("{:>2}. {rendered}\n    {english}\n", index + 1);
    }
}

fn relative(clause: Clause) -> Relative {
    Relative::new(Sentence::new(clause)).expect("a relative")
}

fn sentences() -> Vec<(Clause, &'static str)> {
    vec![
        (
            Clause::new()
                .subject(
                    Noun::new("gub", "na").relative(relative(
                        Clause::new()
                            .object(Noun::new("golt", "ku").case(Case::Accusative))
                            .verb(Verb::new("brek").tense(Tense::Past)),
                    )),
                )
                .verb(Verb::new("plen").tense(Tense::Past)),
            "The reject who broke the door entered.",
        ),
        (
            Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .object(
                    Noun::new("golt", "ku")
                        .relative(relative(
                            Clause::new()
                                .subject(Noun::new("gub", "na"))
                                .verb(Verb::new("brek").tense(Tense::Past)),
                        ))
                        .case(Case::Accusative),
                )
                .verb(Verb::new("huld").tense(Tense::Present)),
            "Woltku holds the door that the reject broke.",
        ),
        (
            Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .adjunct(
                    Noun::new("vult", "ku")
                        .relative(relative(
                            Clause::new()
                                .subject(Noun::new("gub", "na"))
                                .verb(Verb::new("bost").tense(Tense::Present)),
                        ))
                        .case(Case::Locative),
                )
                .verb(Verb::new("plen").tense(Tense::Past)),
            "Woltku entered the vault where the reject waits.",
        ),
        (
            Clause::new()
                .subject(
                    Noun::name("splek", "kanu")
                        .relative(relative(Clause::new().predicate(Noun::new("gub", "na")))),
                )
                .verb(Verb::new("plen").tense(Tense::Past)),
            "Splekanu, who is a reject, entered.",
        ),
        (
            Clause::new()
                .subject(
                    Noun::new("gub", "na").relative(relative(
                        Clause::new()
                            .object(Noun::new("golt", "ku").case(Case::Accusative))
                            .negated()
                            .verb(Verb::new("brek").tense(Tense::Past)),
                    )),
                )
                .verb(Verb::new("plen").tense(Tense::Past)),
            "The reject who did not break the door entered.",
        ),
        (
            Clause::new()
                .subject(
                    Noun::new("gub", "na").relative(
                        Relative::new(
                            Sentence::new(
                                Clause::new()
                                    .object(Noun::new("golt", "ku").case(Case::Accusative))
                                    .verb(Verb::new("brek").tense(Tense::Past)),
                            )
                            .and(Clause::new().verb(Verb::new("huld").tense(Tense::Present))),
                        )
                        .expect("a relative"),
                    ),
                )
                .verb(Verb::new("plen").tense(Tense::Past)),
            "The reject who broke the door and holds it entered.",
        ),
        (
            Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .object(
                    Noun::new("gub", "na")
                        .relative(relative(
                            Clause::new()
                                .object(
                                    Noun::new("golt", "ku")
                                        .relative(relative(
                                            Clause::new()
                                                .subject(Noun::name("splek", "kanu"))
                                                .verb(Verb::new("brek").tense(Tense::Past)),
                                        ))
                                        .case(Case::Accusative),
                                )
                                .verb(Verb::new("huld").tense(Tense::Present)),
                        ))
                        .case(Case::Accusative),
                )
                .verb(Verb::new("glot").tense(Tense::Present).sentient_object()),
            "Woltku sees the reject who holds the door that Splekanu broke.",
        ),
    ]
}
