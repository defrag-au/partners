//! Read the v2 coordination examples aloud.
//!
//! ```sh
//! direnv exec . cargo run -p perpish --example perpish_sentences
//! ```
//!
//! Each entry is the Perpish and the English; the Perpish is rendered through
//! the same module the collection uses, so a coordination that does not parse
//! fails here rather than in the spec.

use perpish::{Case, Clause, Group, Noun, Pronoun, Sentence, Tense, Verb};

fn main() {
    for (index, (sentence, english)) in sentences().iter().enumerate() {
        let rendered = sentence.render().unwrap_or_else(|error| {
            eprintln!("sentence {}: {error}", index + 1);
            std::process::exit(1);
        });
        println!("{:>2}. {rendered}\n    {english}\n", index + 1);
    }
}

fn sentences() -> Vec<(Sentence, &'static str)> {
    vec![
        (
            Sentence::new(
                Clause::new()
                    .subject(Group::new(Noun::name("wolt", "ku")).and(Noun::name("splek", "kanu")))
                    .object(Noun::new("mok", "na").plural().case(Case::Accusative))
                    .verb(Verb::new("kapt").tense(Tense::Present)),
            ),
            "Woltku and Splekanu take the coins.",
        ),
        (
            Sentence::new(
                Clause::new()
                    .subject(Noun::name("wolt", "ku"))
                    .object(
                        Group::new(Noun::new("mok", "na"))
                            .and(Noun::new("golt", "ku"))
                            .case(Case::Accusative),
                    )
                    .verb(Verb::new("huld").tense(Tense::Present)),
            ),
            "Woltku holds the coin and the door.",
        ),
        (
            Sentence::new(
                Clause::new()
                    .subject(Noun::name("wolt", "ku"))
                    .adjunct(Noun::name("splek", "kanu").case(Case::Comitative))
                    .verb(Verb::new("vand").tense(Tense::Present)),
            ),
            "Woltku walks with Splekanu.",
        ),
        (
            Sentence::new(
                Clause::new()
                    .subject(Group::new(Noun::name("wolt", "ku")).and(Noun::name("splek", "kanu")))
                    .verb(Verb::new("vand").tense(Tense::Present)),
            ),
            "Woltku and Splekanu walk.",
        ),
        (
            Sentence::new(
                Clause::new()
                    .subject(Noun::new("vot", "ku"))
                    .verb(Verb::new("sprok").tense(Tense::Present)),
            )
            .and(
                Clause::new()
                    .subject(Noun::name("splek", "kanu"))
                    .verb(Verb::new("plen").tense(Tense::Past)),
            ),
            "The vat wakes and Splekanu entered.",
        ),
        (
            Sentence::new(
                Clause::new()
                    .subject(Noun::new("mok", "na").plural())
                    .predicate(Noun::new("gont", "na").plural()),
            )
            .but(
                Clause::new()
                    .subject(Pronoun::i())
                    .object(Pronoun::it().plural().case(Case::Accusative))
                    .verb(Verb::new("kapt").tense(Tense::Present))
                    .negated(),
            ),
            "The coins are gifts but I do not take them.",
        ),
        (
            Sentence::new(
                Clause::new()
                    .subject(Noun::name("wolt", "ku"))
                    .verb(Verb::new("sprok").tense(Tense::Past)),
            )
            .and(Clause::new().verb(Verb::new("plen").tense(Tense::Past))),
            "Woltku woke and entered.",
        ),
        (
            Sentence::new(
                Clause::new()
                    .subject(Pronoun::you())
                    .object(Noun::new("mok", "na").plural().case(Case::Accusative))
                    .verb(Verb::new("huld").tense(Tense::Present)),
            )
            .or(Clause::new()
                .subject(Pronoun::you())
                .object(Pronoun::it().plural().case(Case::Accusative))
                .verb(Verb::new("huld").tense(Tense::Present))
                .negated()
                .question()),
            "Do you hold the coins or not?",
        ),
        (
            Sentence::new(
                Clause::new()
                    .subject(Pronoun::i())
                    .object(
                        Noun::new("mok", "na")
                            .possessor(
                                Group::new(Noun::name("wolt", "ku"))
                                    .and(Noun::name("splek", "kanu")),
                            )
                            .plural()
                            .case(Case::Accusative),
                    )
                    .verb(Verb::new("kapt").tense(Tense::Present)),
            ),
            "I take Woltku's and Splekanu's coins.",
        ),
    ]
}
