//! Read the Perpish reader aloud.
//!
//! ```sh
//! direnv exec . cargo run -p perpish --example perpish_reader
//! ```
//!
//! Twenty lines of Dr. Vape's lab, in order. Each line is rendered through the
//! same module the collection uses and compared with the text in the corpus, so
//! a grammar or vocabulary change that breaks the reader fails here.

use perpish::{Case, Clause, Noun, Quote, Sentence, Tense, Verb};

struct Line {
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
        println!("{:>2}. {rendered}\n    {}\n", index + 1, line.english);
    }
}

fn noun(root: &str, class: &str) -> Noun {
    Noun::new(root, class)
}

fn name(root: &str, class: &str) -> Noun {
    Noun::name(root, class)
}

fn verb(root: &str, tense: Tense) -> Verb {
    Verb::new(root).tense(tense)
}

fn line(clause: Clause, perpish: &'static str, english: &'static str) -> Line {
    Line {
        clause,
        perpish,
        english,
    }
}

fn lines() -> Vec<Line> {
    vec![
        line(
            Clause::new()
                .subject(noun("vot", "ku"))
                .object(noun("sarn", "na").case(Case::Accusative))
                .verb(verb("huld", Tense::Present)),
            "Votku i sarna u huldem.",
            "The vat holds the batch.",
        ),
        line(
            Clause::new()
                .subject(noun("sarn", "na"))
                .predicate(noun("gub", "na")),
            "Sarna i gubna.",
            "The batch is a reject.",
        ),
        line(
            Clause::new()
                .subject(noun("gub", "na"))
                .object(noun("golt", "ku").case(Case::Accusative))
                .verb(verb("brek", Tense::Past)),
            "Gubna i goltku u brekek.",
            "The reject broke the door.",
        ),
        line(
            Clause::new()
                .subject(name("wolt", "ku"))
                .object(noun("gub", "na").case(Case::Accusative))
                .verb(verb("glot", Tense::Present).sentient_object()),
            "Woltku i gubna u glotemin.",
            "Woltku sees the reject.",
        ),
        line(
            Clause::new()
                .subject(name("wolt", "ku"))
                .object(noun("gub", "na").case(Case::Accusative))
                .negated()
                .verb(verb("drend", Tense::Present).sentient_object()),
            "Woltku i gubna u nu drendemin.",
            "Woltku does not fear the reject.",
        ),
        line(
            Clause::new()
                .subject(name("wolt", "ku"))
                .object(noun("mok", "na").case(Case::Accusative))
                .adjunct(noun("gub", "na").case(Case::Dative))
                .verb(verb("dant", Tense::Present)),
            "Woltku i mokna u gubna e dantem.",
            "Woltku gives the coin to the reject.",
        ),
        line(
            Clause::new()
                .subject(noun("gub", "na"))
                .object(noun("mok", "na").case(Case::Accusative))
                .verb(verb("kapt", Tense::Past)),
            "Gubna i mokna u kaptek.",
            "The reject took the coin.",
        ),
        line(
            Clause::new()
                .subject(noun("gub", "na"))
                .adjunct(noun("vult", "ku").case(Case::Locative))
                .verb(verb("plen", Tense::Past)),
            "Gubna i vultku o plenek.",
            "The reject entered the vault.",
        ),
        line(
            Clause::new()
                .subject(noun("gub", "na"))
                .adjunct(noun("vult", "ku").case(Case::Locative))
                .verb(verb("bost", Tense::Present)),
            "Gubna i vultku o bostem.",
            "The reject waits in the vault.",
        ),
        line(
            Clause::new()
                .subject(name("wolt", "ku"))
                .object(noun("gub", "na").case(Case::Accusative))
                .verb(verb("klev", Tense::Present).sentient_object()),
            "Woltku i gubna u klevemin.",
            "Woltku asks the reject.",
        ),
        line(
            Clause::new()
                .subject(noun("gub", "na"))
                .verb(verb("vask", Tense::Present)),
            "Gubna i vaskem.",
            "The reject answers.",
        ),
        line(
            Clause::new()
                .subject(noun("gub", "na"))
                .quote(
                    Quote::new(Sentence::new(
                        Clause::new()
                            .subject(name("wolt", "ku"))
                            .verb(verb("plen", Tense::Past)),
                    ))
                    .expect("a complement"),
                )
                .verb(verb("plom", Tense::Present)),
            "Gubna i Woltku i plenek ko plomem.",
            "The reject says that Woltku entered.",
        ),
        line(
            Clause::new()
                .subject(name("wolt", "ku"))
                .object(noun("gub", "na").case(Case::Accusative))
                .negated()
                .verb(verb("trost", Tense::Present).sentient_object()),
            "Woltku i gubna u nu trostemin.",
            "Woltku does not believe the reject.",
        ),
        line(
            Clause::new()
                .subject(noun("gub", "na"))
                .adjunct(noun("vult", "ku").case(Case::Locative))
                .negated()
                .verb(verb("plen", Tense::Past)),
            "Gubna i vultku o nu plenek.",
            "The reject did not enter the vault.",
        ),
        line(
            Clause::new()
                .subject(name("wolt", "ku"))
                .object(noun("gub", "na").case(Case::Accusative))
                .verb(verb("skold", Tense::Present).sentient_object()),
            "Woltku i gubna u skoldemin.",
            "Woltku shouts at the reject.",
        ),
        line(
            Clause::new()
                .subject(noun("gub", "na"))
                .verb(verb("frop", Tense::Present)),
            "Gubna i fropem.",
            "The reject flees.",
        ),
        line(
            Clause::new()
                .subject(name("wolt", "ku"))
                .object(noun("gub", "na").case(Case::Accusative))
                .verb(verb("slont", Tense::Present).sentient_object()),
            "Woltku i gubna u slontemin.",
            "Woltku follows the reject.",
        ),
        line(
            Clause::new()
                .subject(noun("gub", "na"))
                .adjunct(noun("kav", "ku").case(Case::Locative))
                .verb(verb("plen", Tense::Past)),
            "Gubna i kavku o plenek.",
            "The reject entered the cave.",
        ),
        line(
            Clause::new()
                .subject(name("wolt", "ku"))
                .adjunct(noun("kav", "ku").case(Case::Locative))
                .verb(verb("bost", Tense::Present)),
            "Woltku i kavku o bostem.",
            "Woltku waits in the cave.",
        ),
        line(
            Clause::new()
                .subject(name("wolt", "ku"))
                .object(noun("gub", "na").case(Case::Accusative))
                .negated()
                .verb(verb("trep", Tense::Present).sentient_object()),
            "Woltku i gubna u nu trepemin.",
            "Woltku does not find the reject.",
        ),
    ]
}
