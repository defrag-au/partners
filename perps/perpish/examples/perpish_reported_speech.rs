//! Read the reported-speech examples aloud.
//!
//! ```sh
//! direnv exec . cargo run -p perpish --example perpish_reported_speech
//! ```
//!
//! Each entry is the Perpish and the English; the Perpish is rendered through
//! the same module the collection uses, so a complement that does not parse
//! fails here rather than in the spec.

use perpish::{Case, Clause, Noun, Pronoun, Quote, Relative, Sentence, Tense, Verb};

fn main() {
    for (index, (sentence, english)) in sentences().iter().enumerate() {
        let rendered = sentence.render().unwrap_or_else(|error| {
            eprintln!("sentence {}: {error}", index + 1);
            std::process::exit(1);
        });
        println!("{:>2}. {rendered}\n    {english}\n", index + 1);
    }
}

fn complement(clause: Clause) -> Quote {
    Quote::new(Sentence::new(clause)).expect("a complement")
}

fn sentences() -> Vec<(Clause, &'static str)> {
    vec![
        (
            Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .quote(complement(
                    Clause::new()
                        .subject(Noun::new("gub", "na"))
                        .object(Noun::new("golt", "ku").case(Case::Accusative))
                        .verb(Verb::new("brek").tense(Tense::Past)),
                ))
                .verb(Verb::new("plom").tense(Tense::Present)),
            "Woltku says that the reject broke the door.",
        ),
        (
            Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .quote(complement(
                    Clause::new()
                        .subject(Noun::new("golt", "ku"))
                        .verb(Verb::new("brek").tense(Tense::Past))
                        .question(),
                ))
                .verb(Verb::new("klev").tense(Tense::Present)),
            "Woltku asks whether the door broke.",
        ),
        (
            Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .quote(complement(
                    Clause::new()
                        .subject(Noun::new("golt", "ku"))
                        .verb(Verb::new("brek").tense(Tense::Past)),
                ))
                .adjunct(Noun::name("splek", "kanu").case(Case::Dative))
                .verb(Verb::new("skolt").tense(Tense::Present)),
            "Woltku tells Splekanu that the door broke.",
        ),
        (
            Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .quote(complement(
                    Clause::new()
                        .subject(Noun::new("gub", "na"))
                        .object(Noun::new("golt", "ku").case(Case::Accusative))
                        .verb(Verb::new("brek").tense(Tense::Past)),
                ))
                .negated()
                .verb(Verb::new("plom").tense(Tense::Present)),
            "Woltku does not say that the reject broke the door.",
        ),
        (
            Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .quote(
                    Quote::new(
                        Sentence::new(
                            Clause::new()
                                .subject(Noun::new("golt", "ku"))
                                .verb(Verb::new("brek").tense(Tense::Past)),
                        )
                        .and(
                            Clause::new()
                                .subject(Noun::new("gub", "na"))
                                .verb(Verb::new("plen").tense(Tense::Past)),
                        ),
                    )
                    .expect("a complement"),
                )
                .verb(Verb::new("plom").tense(Tense::Present)),
            "Woltku says that the door broke and the reject entered.",
        ),
        (
            Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .quote(complement(
                    Clause::new()
                        .subject(Noun::name("splek", "kanu"))
                        .quote(complement(
                            Clause::new()
                                .subject(Noun::new("golt", "ku"))
                                .verb(Verb::new("brek").tense(Tense::Past)),
                        ))
                        .verb(Verb::new("plom").tense(Tense::Present)),
                ))
                .verb(Verb::new("muld").tense(Tense::Present)),
            "Woltku thinks that Splekanu says that the door broke.",
        ),
        (
            Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .quote(complement(
                    Clause::new()
                        .subject(Pronoun::i())
                        .verb(Verb::new("tesk").tense(Tense::Present)),
                ))
                .verb(Verb::new("plom").tense(Tense::Present)),
            "Woltku says: \"I work.\" (direct)",
        ),
        (
            Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .quote(complement(
                    Clause::new()
                        .subject(Pronoun::they())
                        .verb(Verb::new("tesk").tense(Tense::Present)),
                ))
                .verb(Verb::new("plom").tense(Tense::Present)),
            "Woltku says that he works. (indirect)",
        ),
        (
            Clause::new()
                .subject(
                    Noun::new("gub", "na").relative(
                        Relative::new(Sentence::new(
                            Clause::new()
                                .subject(Noun::name("wolt", "ku"))
                                .quote(complement(
                                    Clause::new()
                                        .subject(Noun::new("golt", "ku"))
                                        .verb(Verb::new("brek").tense(Tense::Past)),
                                ))
                                .verb(Verb::new("plom").tense(Tense::Past)),
                        ))
                        .expect("a relative"),
                    ),
                )
                .verb(Verb::new("plen").tense(Tense::Past)),
            "The reject who said that the door broke entered.",
        ),
        (
            Clause::new()
                .subject(Noun::low_name("wolt"))
                .quote(
                    Quote::new(
                        Sentence::new(
                            Clause::new()
                                .subject(Noun::low("golt"))
                                .verb(Verb::new("brek").tense(Tense::Past)),
                        )
                        .and(
                            Clause::new()
                                .subject(Noun::low("gub"))
                                .verb(Verb::new("plen").tense(Tense::Past)),
                        ),
                    )
                    .expect("a complement"),
                )
                .verb(Verb::new("plom").tense(Tense::Present)),
            "Woltku says that the door broke and the reject entered. (Low)",
        ),
    ]
}
