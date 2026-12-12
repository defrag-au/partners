//! Read the conditional examples aloud.
//!
//! ```sh
//! direnv exec . cargo run -p perpish --example perpish_conditionals
//! ```
//!
//! Each entry is the Perpish and the English; the Perpish is rendered through
//! the same module the collection uses, so a conditional that does not parse
//! fails here rather than in the spec.

use perpish::{Case, Clause, Condition, Mood, Noun, Quote, Sentence, Tense, Verb};

fn main() {
    for (index, (sentence, english)) in sentences().iter().enumerate() {
        let rendered = sentence.render().unwrap_or_else(|error| {
            eprintln!("sentence {}: {error}", index + 1);
            std::process::exit(1);
        });
        println!("{:>2}. {rendered}\n    {english}\n", index + 1);
    }
}

fn condition(clause: Clause) -> Condition {
    Condition::new(Sentence::new(clause)).expect("a condition")
}

fn sentences() -> Vec<(Sentence, &'static str)> {
    let opened = || {
        Clause::new()
            .subject(Noun::new("golt", "ku"))
            .verb(Verb::new("brek").tense(Tense::Past))
    };
    let entered = || {
        Clause::new()
            .subject(Noun::new("gub", "na"))
            .verb(Verb::new("plen").tense(Tense::Past))
    };

    vec![
        (
            Sentence::new(entered()).condition(condition(opened())),
            "If the door broke, the reject entered.",
        ),
        (
            Sentence::new(
                Clause::new()
                    .subject(Noun::new("gub", "na"))
                    .verb(Verb::new("plen").tense(Tense::Future)),
            )
            .condition(condition(
                Clause::new()
                    .subject(Noun::new("golt", "ku"))
                    .verb(Verb::new("brek").tense(Tense::Present)),
            )),
            "If the door breaks, the reject will enter.",
        ),
        (
            Sentence::new(entered()).condition(condition(
                Clause::new()
                    .subject(Noun::new("golt", "ku"))
                    .negated()
                    .verb(Verb::new("brek").tense(Tense::Past)),
            )),
            "If the door did not break, the reject entered.",
        ),
        (
            Sentence::new(
                Clause::new()
                    .mood(Mood::Must)
                    .verb(Verb::new("plen").tense(Tense::Present)),
            )
            .condition(condition(
                Clause::new()
                    .subject(Noun::new("gub", "na"))
                    .object(Noun::new("golt", "ku").case(Case::Accusative))
                    .verb(Verb::new("brek").tense(Tense::Past)),
            )),
            "If the reject broke the door, [he] must enter.",
        ),
        (
            Sentence::new(
                Clause::new()
                    .subject(Noun::new("gub", "na"))
                    .verb(Verb::new("plen").tense(Tense::Present))
                    .question(),
            )
            .condition(condition(opened())),
            "If the door broke, did the reject enter?",
        ),
        (
            Sentence::new(entered()).condition(
                Condition::new(
                    Sentence::new(opened()).and(
                        Clause::new()
                            .subject(Noun::new("vult", "ku"))
                            .verb(Verb::new("brek").tense(Tense::Past)),
                    ),
                )
                .expect("a condition"),
            ),
            "If the door broke and the vault broke, the reject entered.",
        ),
        (
            Sentence::new(entered())
                .and(
                    Clause::new()
                        .subject(Noun::new("vult", "ku"))
                        .verb(Verb::new("brek").tense(Tense::Past)),
                )
                .condition(condition(opened())),
            "If the door broke, the reject entered and the vault broke.",
        ),
        (
            Sentence::new(entered())
                .condition(condition(
                    Clause::new()
                        .subject(Noun::new("vult", "ku"))
                        .verb(Verb::new("brek").tense(Tense::Past)),
                ))
                .condition(condition(opened())),
            "If the door broke, then if the vault broke, the reject entered.",
        ),
        (
            Sentence::new(
                Clause::new()
                    .subject(Noun::new("wolt", "ku"))
                    .quote(
                        Quote::new(Sentence::new(entered()).condition(condition(opened())))
                            .expect("a complement"),
                    )
                    .verb(Verb::new("plom").tense(Tense::Present)),
            ),
            "Woltku says that if the door broke, the reject entered.",
        ),
        (
            Sentence::new(
                Clause::new()
                    .subject(Noun::low_name("wolt"))
                    .quote(
                        Quote::new(
                            Sentence::new(
                                Clause::new()
                                    .subject(Noun::low("gub"))
                                    .verb(Verb::new("plen").tense(Tense::Past)),
                            )
                            .condition(condition(
                                Clause::new()
                                    .subject(Noun::low("golt"))
                                    .verb(Verb::new("brek").tense(Tense::Past)),
                            )),
                        )
                        .expect("a complement"),
                    )
                    .verb(Verb::new("plom").tense(Tense::Present)),
            ),
            "Woltku says that if the door broke, the reject entered. (Low)",
        ),
    ]
}
