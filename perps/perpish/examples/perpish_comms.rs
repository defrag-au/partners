//! In-world communications in Perpish, asserted against the grammar.
//!
//! ```sh
//! direnv exec . cargo run -p perpish --example perpish_comms
//! ```
//!
//! These are the lines quoted in the compositor's `docs/perps-canon.md`. The register is mixed
//! on purpose: the lab's notices are High Perpish, the street's lines are Low,
//! and the particles are shared.

use perpish::{Case, Clause, Noun, Tense, Verb};

struct Line {
    register: &'static str,
    clause: Clause,
    perpish: &'static str,
    english: &'static str,
}

fn main() {
    for (index, line) in lines().iter().enumerate() {
        let rendered = line.clause.render().unwrap_or_else(|error| {
            eprintln!("line {}: {error}", index + 1);
            std::process::exit(1);
        });
        assert_eq!(rendered, line.perpish, "line {}", index + 1);
        println!(
            "{:>2}. [{}] {}\n    {}",
            index + 1,
            line.register,
            rendered,
            line.english
        );
    }
}

fn line(
    register: &'static str,
    clause: Clause,
    perpish: &'static str,
    english: &'static str,
) -> Line {
    Line {
        register,
        clause,
        perpish,
        english,
    }
}

fn lines() -> Vec<Line> {
    vec![
        // The lab's notices — High Perpish.
        line(
            "lab",
            Clause::new()
                .subject(Noun::new("vot", "ku"))
                .verb(Verb::new("sprok").tense(Tense::Present)),
            "Votku i sprokem.",
            "The vat wakes.",
        ),
        line(
            "lab",
            Clause::new()
                .subject(Noun::new("sarn", "na"))
                .adjunct(Noun::new("vot", "ku").case(Case::Locative))
                .verb(Verb::new("plen").tense(Tense::Present)),
            "Sarna i votku o plenem.",
            "The batch enters the vat.",
        ),
        line(
            "lab",
            Clause::new()
                .subject(Noun::new("vot", "ku"))
                .object(Noun::new("sarn", "na").case(Case::Accusative))
                .verb(Verb::new("huld").tense(Tense::Present)),
            "Votku i sarna u huldem.",
            "The vat holds the batch.",
        ),
        line(
            "lab",
            Clause::new()
                .subject(Noun::new("sarn", "na"))
                .predicate(Noun::new("gub", "na")),
            "Sarna i gubna.",
            "The batch is a reject.",
        ),
        line(
            "lab",
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .object(Noun::new("vult", "ku").case(Case::Accusative))
                .verb(Verb::new("kend").tense(Tense::Present)),
            "Gubna i vultku u kendem.",
            "The reject keeps the vault.",
        ),
        line(
            "lab",
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .object(Noun::new("vult", "ku").case(Case::Accusative))
                .verb(Verb::new("drend").tense(Tense::Present))
                .question(),
            "Gubna i vultku u drendem ke.",
            "Does the reject fear the vault?",
        ),
        // The street — Low Perpish and the fixed crypto words.
        line(
            "street",
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .verb(Verb::new("jeet").tense(Tense::Present)),
            "Gubna i jeetem.",
            "The reject leaves.",
        ),
        line(
            "street",
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .object(Noun::low("bags").case(Case::Accusative))
                .verb(Verb::new("kapt").tense(Tense::Past)),
            "Gubna i bags u kaptek.",
            "The reject took the bags.",
        ),
        line(
            "street",
            Clause::new()
                .subject(Noun::low("anon"))
                .object(Noun::low("floor").case(Case::Accusative))
                .verb(Verb::new("bant").tense(Tense::Present)),
            "Anon i floor u bantem.",
            "The nameless one buys the floor.",
        ),
        line(
            "street",
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .adjunct(Noun::new("brog", "na").case(Case::Ablative))
                .verb(Verb::new("jeet").tense(Tense::Present)),
            "Gubna i brogna ha jeetem.",
            "The reject leaves the city.",
        ),
        line(
            "street",
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .object(Noun::new("prand", "na").case(Case::Accusative))
                .verb(Verb::new("palt").tense(Tense::Present)),
            "Gubna i prandna u paltem.",
            "The reject pays the price.",
        ),
        // The work — mission and district lines.
        line(
            "mission",
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .object(Noun::new("pulv", "na").case(Case::Accusative))
                .adjunct(Noun::new("brog", "na").case(Case::Ablative))
                .verb(Verb::new("plakt").tense(Tense::Present)),
            "Gubna i pulvna u brogna ha plaktem.",
            "The reject carries the ash out of the city.",
        ),
        line(
            "mission",
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .object(Noun::low("klen").case(Case::Accusative))
                .adjunct(Noun::new("brog", "na").case(Case::Dative))
                .verb(Verb::new("dant").tense(Tense::Present)),
            "Gubna i klen u brogna e dantem.",
            "The reject gives bread to the city.",
        ),
        line(
            "mission",
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .adjunct(Noun::new("brog", "na").case(Case::Locative))
                .verb(Verb::new("plen").tense(Tense::Present)),
            "Gubna i brogna o plenem.",
            "The reject enters the city.",
        ),
        line(
            "mission",
            Clause::new()
                .subject(Noun::new("tesk", "na"))
                .predicate(Noun::new("gont", "na")),
            "Teskna i gontna.",
            "The task is a gift.",
        ),
        line(
            "order",
            Clause::new()
                .adjunct(Noun::new("vult", "ku").case(Case::Allative))
                .verb(Verb::new("plen")),
            "Vultku wo plen.",
            "Enter the vault.",
        ),
    ]
}
