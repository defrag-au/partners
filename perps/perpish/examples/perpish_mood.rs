//! Read the mood examples aloud.
//!
//! ```sh
//! direnv exec . cargo run -p perpish --example perpish_mood
//! ```
//!
//! Each entry is the Perpish and the English; the Perpish is rendered through
//! the same module the collection uses, so a mood that does not parse fails
//! here rather than in the spec.

use perpish::{Case, Clause, Mood, Noun, Quote, Relative, Sentence, Tense, Verb};

fn main() {
    for (index, (sentence, english)) in sentences().iter().enumerate() {
        let rendered = sentence.render().unwrap_or_else(|error| {
            eprintln!("sentence {}: {error}", index + 1);
            std::process::exit(1);
        });
        println!("{:>2}. {rendered}\n    {english}\n", index + 1);
    }
}

fn modal(mood: Mood) -> Clause {
    Clause::new()
        .subject(Noun::name("wolt", "ku"))
        .object(Noun::new("golt", "ku").case(Case::Accusative))
        .mood(mood)
        .verb(Verb::new("brek").tense(Tense::Present))
}

fn complement(clause: Clause) -> Quote {
    Quote::new(Sentence::new(clause)).expect("a complement")
}

fn sentences() -> Vec<(Clause, &'static str)> {
    vec![
        (modal(Mood::Can), "Woltku can break the door."),
        (modal(Mood::Cannot), "Woltku cannot break the door."),
        (
            modal(Mood::Can).negated(),
            "Woltku can refrain from breaking the door.",
        ),
        (modal(Mood::May), "Woltku may break the door."),
        (modal(Mood::MayNot), "Woltku may not break the door."),
        (modal(Mood::Must), "Woltku must break the door."),
        (
            modal(Mood::Must).negated(),
            "Woltku must not break the door.",
        ),
        (modal(Mood::NeedNot), "Woltku need not break the door."),
        (
            modal(Mood::Cannot).hedged(),
            "Perhaps Woltku cannot break the door.",
        ),
        (
            modal(Mood::Must).negated().hedged(),
            "Perhaps Woltku must not break the door.",
        ),
        (
            Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .mood(Mood::Must)
                .predicate(Noun::new("gub", "na")),
            "Woltku must be a reject.",
        ),
        (
            Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .quote(complement(
                    Clause::new()
                        .subject(Noun::new("gub", "na"))
                        .object(Noun::new("golt", "ku").case(Case::Accusative))
                        .mood(Mood::Cannot)
                        .verb(Verb::new("brek").tense(Tense::Past)),
                ))
                .verb(Verb::new("plom").tense(Tense::Present)),
            "Woltku says that the reject could not break the door.",
        ),
        (
            Clause::new()
                .subject(
                    Noun::new("gub", "na").relative(
                        Relative::new(Sentence::new(
                            Clause::new()
                                .object(Noun::new("golt", "ku").case(Case::Accusative))
                                .mood(Mood::Must)
                                .negated()
                                .verb(Verb::new("brek").tense(Tense::Past)),
                        ))
                        .expect("a relative"),
                    ),
                )
                .verb(Verb::new("plen").tense(Tense::Past)),
            "The reject who must not break the door entered.",
        ),
        (modal(Mood::Can).question(), "Can Woltku break the door?"),
        (Clause::new().verb(Verb::new("brek")), "Break. (imperative)"),
        (
            Clause::new().verb(Verb::new("brek")).negated(),
            "Do not break. (negative imperative)",
        ),
    ]
}
