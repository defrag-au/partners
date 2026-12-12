//! Read ten lines that use the lore lexicon.
//!
//! ```sh
//! direnv exec . cargo run -p perpish --example perpish_lore_reader
//! ```
//!
//! These roots come from `data/concepts.psv` and are not in the naming pool.
//! The example looks each one up by its gloss, so it follows the generated
//! inventory rather than hard-coding a root id.

use perpish::{Case, Clause, Lexicon, Noun, Root, Tense, Verb};

fn main() {
    let lexicon = Lexicon::embedded();
    for (index, (clause, english)) in lines(lexicon).iter().enumerate() {
        let rendered = clause.render().unwrap_or_else(|error| {
            eprintln!("line {}: {error}", index + 1);
            std::process::exit(1);
        });
        println!("{:>2}. {rendered}\n    {english}\n", index + 1);
    }
}

fn lore<'a>(lexicon: &'a Lexicon, gloss: &str) -> &'a Root {
    lexicon
        .lore_roots
        .iter()
        .find(|root| root.gloss == gloss)
        .unwrap_or_else(|| panic!("no lore root for `{gloss}`"))
}

fn lines(lexicon: &Lexicon) -> Vec<(Clause, &'static str)> {
    vec![
        (
            Clause::new()
                .subject(Noun::new(&lore(lexicon, "squad").id, "na"))
                .adjunct(Noun::new(&lore(lexicon, "district").id, "ku").case(Case::Locative))
                .verb(Verb::new("plen").tense(Tense::Past)),
            "The squad entered the district.",
        ),
        (
            Clause::new()
                .subject(Noun::new(&lore(lexicon, "medic").id, "na"))
                .object(Noun::new("klint", "na").case(Case::Accusative))
                .verb(Verb::new("spold").tense(Tense::Present)),
            "The medic treats the wound.",
        ),
        (
            Clause::new()
                .subject(Noun::new(&lore(lexicon, "warden").id, "na"))
                .object(Noun::new("vult", "ku").case(Case::Accusative))
                .verb(Verb::new(&lore(lexicon, "close").id).tense(Tense::Present)),
            "The warden closes the vault.",
        ),
        (
            Clause::new()
                .subject(Noun::new(&lore(lexicon, "squad").id, "na"))
                .object(Noun::new(&lore(lexicon, "warden").id, "na").case(Case::Accusative))
                .verb(Verb::new("drend").tense(Tense::Present).sentient_object()),
            "The squad fears the warden.",
        ),
        (
            Clause::new()
                .subject(Noun::new(&lore(lexicon, "mission").id, "na"))
                .predicate(Noun::new(&lore(lexicon, "secret").id, "na")),
            "The mission is a secret.",
        ),
        (
            Clause::new()
                .subject(Noun::new(&lore(lexicon, "broker").id, "na"))
                .object(Noun::new("mok", "na").case(Case::Accusative))
                .verb(Verb::new("kapt").tense(Tense::Past)),
            "The broker took the coin.",
        ),
        (
            Clause::new()
                .subject(Noun::new(&lore(lexicon, "law").id, "na"))
                .object(Noun::new(&lore(lexicon, "raid").id, "na").case(Case::Accusative))
                .verb(Verb::new(&lore(lexicon, "forbid").id).tense(Tense::Present)),
            "The law forbids the raid.",
        ),
        (
            Clause::new()
                .subject(Noun::new(&lore(lexicon, "runner").id, "na"))
                .object(Noun::new(&lore(lexicon, "message").id, "na").case(Case::Accusative))
                .verb(Verb::new("plakt").tense(Tense::Present)),
            "The runner carries the message.",
        ),
        (
            Clause::new()
                .subject(Noun::new(&lore(lexicon, "engineer").id, "na"))
                .object(Noun::new("turm", "ku").case(Case::Accusative))
                .verb(Verb::new("prakt").tense(Tense::Present)),
            "The engineer builds the tower.",
        ),
        (
            Clause::new()
                .subject(Noun::new(&lore(lexicon, "judge").id, "na"))
                .object(Noun::new(&lore(lexicon, "ledger").id, "na").case(Case::Accusative))
                .verb(Verb::new("glot").tense(Tense::Present)),
            "The judge sees the ledger.",
        ),
    ]
}
