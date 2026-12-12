//! Sentence building — the clause grammar from the spec.
//!
//! Names are one word; a clause is the same pieces in order. Perpish is strict
//! SOV and head-final, so rendering is assembly rather than reordering:
//!
//! ```text
//! [address] [adjective] noun CASE  [adjective] noun CASE  [predicate] [nu] verb [ke]
//! ```
//!
//! An address is clause-initial and takes `ya`; a predicate noun is bare, with
//! no case particle, so *A is B* needs no copula. A numeral is a modifier before
//! its noun: `skop moknan`, *three coins*.
//!
//! A slot may be a pronoun instead of a noun — `va`, `vu`, `ve`, `vo`, plural
//! `-n` — which takes the case particle and nothing else.
//!
//! A noun is either **filed** (High Perpish, root + class stem: `Splekanu`,
//! `mokna`) or **bare** (Low Perpish, the root alone: `Splek`, `mok`). A bare
//! noun takes no plural marker, because `-n` after a closed root would be an
//! illegal coda. A proper noun may also be a name-only stem — `Vaktik`, or
//! filed as `Vaktiku` — which means nothing and is never a common noun.
//!
//! A relative clause is a [`Relative`] wrapping a [`Sentence`]: it precedes its
//! head and ends in `ʃ`, spoken `shi`. [`Noun::relative`] attaches it; the head
//! keeps its own case particle and the gap's role is inferred. The input is a
//! `Sentence` because a coordinated relative is one chain closed by a single
//! marker.
//!
//! A complement clause is a [`Quote`] wrapping a `Sentence`: it sits in the
//! object position and ends in `ko`. [`Clause::quote`] attaches it; the matrix
//! verb is one of speech or thought. The same construction reads as direct or
//! indirect quotation — the pronouns decide (`va` direct, `ve` indirect) — and
//! tense does not shift.
//!
//! Casing follows English: the first word of a sentence and proper names
//! ([`Noun::name`], [`Noun::low_name`]) are capitalised; common nouns, verbs
//! and particles are not.
//!
//! Every part is validated against the lexicon, so a phrase cannot name a root
//! that does not exist or use a filing stem as a verb. Rendering reuses
//! [`morphology`], which means the haplology that builds
//! `Harna` from `harn` + `na` applies here too — a sentence and a designation
//! can never disagree about how a word is spelled.
//!
//! ```no_run
//! use perpish::phrase::{Case, Clause, Noun, Tense, Verb};
//!
//! let sentence = Clause::new()
//!     .subject(Noun::new("harn", "na").case(Case::Nominative))
//!     .object(Noun::new("mok", "na").case(Case::Accusative))
//!     .verb(Verb::new("trok").tense(Tense::Present))
//!     .render()
//!     .expect("a clause");
//!
//! assert_eq!(sentence, "Harna i mokna u trokem.");
//! ```

use std::fmt;

use crate::lexicon::{Lexicon, Register, Root, RootClass};
use crate::morphology;
use crate::numeral::Numeral;
use crate::orthography;
use crate::validate;

/// The twelve cases. Five are single vowels; the rest are CV particles whose
/// onset no class stem uses, so a case cannot be read as vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    /// `i` — the subject.
    Nominative,
    /// `u` — the object.
    Accusative,
    /// `a` — of, belonging to.
    Genitive,
    /// `e` — to, for a recipient.
    Dative,
    /// `o` — at, in, on.
    Locative,
    /// `ha` — from, out of.
    Ablative,
    /// `wo` — to, toward a place.
    Allative,
    /// `pa` — using, by means of.
    Instrumental,
    /// `fe` — together with.
    Comitative,
    /// `shu` — some of, part of.
    Partitive,
    /// `ya` — addressing.
    Vocative,
    /// `cho` — because of.
    Causal,
}

impl Case {
    pub fn particle(self) -> &'static str {
        match self {
            Self::Nominative => "i",
            Self::Accusative => "u",
            Self::Genitive => "a",
            Self::Dative => "e",
            Self::Locative => "o",
            Self::Ablative => "ha",
            Self::Allative => "wo",
            Self::Instrumental => "pa",
            Self::Comitative => "fe",
            Self::Partitive => "shu",
            Self::Vocative => "ya",
            Self::Causal => "cho",
        }
    }
}

/// Verbs carry a tense suffix; a verb with none is an imperative.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tense {
    /// `-em` — present or habitual.
    Present,
    /// `-ek` — past.
    Past,
    /// `-un` — future.
    Future,
}

impl Tense {
    pub fn suffix(self) -> &'static str {
        match self {
            Self::Present => "em",
            Self::Past => "ek",
            Self::Future => "un",
        }
    }
}

/// A noun phrase: an optional possessor, an optional numeral, an optional
/// adjective, a root plus its filing class, an optional plural, and a case
/// particle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Noun {
    root: String,
    class: Option<String>,
    adjective: Option<String>,
    relative: Option<Box<Relative>>,
    possessor: Option<Box<Term>>,
    numeral: Option<Numeral>,
    plural: bool,
    proper: bool,
    case: Case,
}

impl Noun {
    /// A filed noun: High Perpish, the root plus its class stem — `Harna`,
    /// `mokna`.
    pub fn new(root: &str, class: &str) -> Self {
        Self {
            root: root.to_string(),
            class: Some(class.to_string()),
            adjective: None,
            relative: None,
            possessor: None,
            numeral: None,
            plural: false,
            proper: false,
            case: Case::Nominative,
        }
    }

    /// A proper noun: a Perp's designation label rather than a common word.
    /// A name is capitalised wherever it falls in the clause, the way English
    /// capitalises a name.
    pub fn name(root: &str, class: &str) -> Self {
        Self {
            proper: true,
            ..Self::new(root, class)
        }
    }

    /// A bare noun: Low Perpish, the root without a class stem — `mok`, *coin*
    /// (High `mokna`).
    pub fn low(root: &str) -> Self {
        Self {
            root: root.to_string(),
            class: None,
            adjective: None,
            relative: None,
            possessor: None,
            numeral: None,
            plural: false,
            proper: false,
            case: Case::Nominative,
        }
    }

    /// A bare root used as a name — the Low form of a designation: `Splek`
    /// (High `Splekanu`). Capitalised wherever it falls.
    pub fn low_name(root: &str) -> Self {
        Self {
            proper: true,
            ..Self::low(root)
        }
    }

    /// A relative clause before the head: `Goltku u brekek ʃ gubna`, *the reject
    /// who broke the door*. The head keeps its own case particle; the clause's
    /// gap — subject, object or adjunct — is inferred.
    pub fn relative(mut self, relative: Relative) -> Self {
        self.relative = Some(Box::new(relative));
        self
    }

    /// A noun phrase in the genitive, placed before its head: `Splekanu a
    /// mokna`, *Splekanu's coin*. The possessor's case is forced to genitive so
    /// a caller cannot produce a possessor that reads as an object.
    pub fn possessor(mut self, term: impl Into<Term>) -> Self {
        let mut term = term.into();
        term.set_case(Case::Genitive);
        self.possessor = Some(Box::new(term));
        self
    }

    /// A cardinal quantity before the noun: `skop moknan`, *three coins*.
    pub fn numeral(mut self, numeral: Numeral) -> Self {
        self.numeral = Some(numeral);
        self
    }

    /// A quality root used attributively, before the noun: `-sk`.
    pub fn adjective(mut self, root: &str) -> Self {
        self.adjective = Some(root.to_string());
        self
    }

    /// A plural in High Perpish takes `-n` after the class stem. A bare Low
    /// noun takes no plural marker: a closed root would turn `-n` into an
    /// illegal coda, so number is carried by a quantifier or the context.
    pub fn plural(mut self) -> Self {
        self.plural = true;
        self
    }

    pub fn case(mut self, case: Case) -> Self {
        self.case = case;
        self
    }
}

/// A verb phrase: an action root, an optional tense, and whether the object is
/// a person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verb {
    root: String,
    tense: Option<Tense>,
    sentient_object: bool,
}

impl Verb {
    pub fn new(root: &str) -> Self {
        Self {
            root: root.to_string(),
            tense: None,
            sentient_object: false,
        }
    }

    pub fn tense(mut self, tense: Tense) -> Self {
        self.tense = Some(tense);
        self
    }

    /// Marks that the thing acted on is a Perp rather than a thing — `-in`.
    pub fn sentient_object(mut self) -> Self {
        self.sentient_object = true;
        self
    }
}

/// A pronoun: a closed-set function word standing in for a noun phrase.
///
/// Pronouns carry no case inflection; the particle follows the word, exactly
/// as it does after a noun: `va i`, *I (subject)*. The plural is `-n`: `van`,
/// *we*. The third person has two forms — [`Pronoun::they`] for a Perp and
/// [`Pronoun::it`] for everything else — and a sheep, on Dolly's account, takes
/// `ve` like a Perp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pronoun {
    word: PronounWord,
    plural: bool,
    case: Case,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PronounWord {
    I,
    You,
    They,
    It,
}

impl Pronoun {
    /// `va` — I.
    pub fn i() -> Self {
        Self::new(PronounWord::I)
    }

    /// `vu` — you.
    pub fn you() -> Self {
        Self::new(PronounWord::You)
    }

    /// `ve` — they, a person. The only third-person form a Perp has.
    pub fn they() -> Self {
        Self::new(PronounWord::They)
    }

    /// `vo` — it, a thing.
    pub fn it() -> Self {
        Self::new(PronounWord::It)
    }

    fn new(word: PronounWord) -> Self {
        Self {
            word,
            plural: false,
            case: Case::Nominative,
        }
    }

    pub fn plural(mut self) -> Self {
        self.plural = true;
        self
    }

    pub fn case(mut self, case: Case) -> Self {
        self.case = case;
        self
    }

    fn surface(&self) -> String {
        let base = match self.word {
            PronounWord::I => "va",
            PronounWord::You => "vu",
            PronounWord::They => "ve",
            PronounWord::It => "vo",
        };
        if self.plural {
            format!("{base}n")
        } else {
            base.to_string()
        }
    }
}

/// A conjunction between two coordinated units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Connector {
    /// `ka` — and.
    And,
    /// `to` — but.
    But,
    /// `po` — or.
    Or,
}

impl Connector {
    pub fn word(self) -> &'static str {
        match self {
            Self::And => "ka",
            Self::But => "to",
            Self::Or => "po",
        }
    }
}

/// A coordinated phrase: two or more terms joined by connectors. The case
/// particle of the phrase belongs to the final member; earlier members are in
/// the citation form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    members: Vec<(Option<Connector>, Term)>,
}

impl Group {
    pub fn new(first: impl Into<Term>) -> Self {
        Self {
            members: vec![(None, first.into())],
        }
    }

    pub fn and(self, term: impl Into<Term>) -> Self {
        self.join(Connector::And, term)
    }

    pub fn but(self, term: impl Into<Term>) -> Self {
        self.join(Connector::But, term)
    }

    pub fn or(self, term: impl Into<Term>) -> Self {
        self.join(Connector::Or, term)
    }

    /// Set the case of the group; it lands on the final conjunct.
    pub fn case(mut self, case: Case) -> Self {
        self.set_case(case);
        self
    }

    fn join(mut self, connector: Connector, term: impl Into<Term>) -> Self {
        self.members.push((Some(connector), term.into()));
        self
    }

    fn set_case(&mut self, case: Case) {
        if let Some((_, last)) = self.members.last_mut() {
            last.set_case(case);
        }
    }
}

/// A clause slot: a noun phrase, a pronoun or a coordinated group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Term {
    Noun(Noun),
    Pronoun(Pronoun),
    Group(Group),
}

impl From<Noun> for Term {
    fn from(noun: Noun) -> Self {
        Self::Noun(noun)
    }
}

impl From<Pronoun> for Term {
    fn from(pronoun: Pronoun) -> Self {
        Self::Pronoun(pronoun)
    }
}

impl From<Group> for Term {
    fn from(group: Group) -> Self {
        Self::Group(group)
    }
}

impl Term {
    fn set_case(&mut self, case: Case) {
        match self {
            Self::Noun(noun) => noun.case = case,
            Self::Pronoun(pronoun) => pronoun.case = case,
            Self::Group(group) => group.set_case(case),
        }
    }
}

/// A modal value: ability, permission or obligation, positive or negative.
///
/// A negative value carries its own `nu` before the particle; the clause's own
/// negation puts `nu` after it, so the operator nearer the verb has the narrower
/// scope — `nu ki` is *cannot*, `ki nu` is *can refrain*.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    /// `ki` — can, is able.
    Can,
    /// `nu ki` — cannot.
    Cannot,
    /// `pi` — may, is permitted.
    May,
    /// `nu pi` — may not, is not permitted.
    MayNot,
    /// `si` — must, is obliged.
    Must,
    /// `nu si` — need not, is not obliged.
    NeedNot,
}

impl Mood {
    /// The particles that spell the value, before the clause's final predicate.
    pub fn words(self) -> &'static [&'static str] {
        match self {
            Self::Can => &["ki"],
            Self::Cannot => &["nu", "ki"],
            Self::May => &["pi"],
            Self::MayNot => &["nu", "pi"],
            Self::Must => &["si"],
            Self::NeedNot => &["nu", "si"],
        }
    }
}

/// A strict-SOV clause: an optional address, subject, object, adjuncts and
/// predicate, then mood, negation, the verb and the question particle.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Clause {
    address: Option<Term>,
    subject: Option<Term>,
    quote: Option<Box<Quote>>,
    object: Option<Term>,
    predicate: Option<Term>,
    adjuncts: Vec<Term>,
    mood: Option<Mood>,
    hedged: bool,
    verb: Option<Verb>,
    negated: bool,
    question: bool,
}

impl Clause {
    pub fn new() -> Self {
        Self::default()
    }

    /// A clause-initial vocative: `Wolt ya, ...`. The address's case is forced
    /// to vocative, and the romanisation writes a comma after it.
    pub fn address(mut self, term: impl Into<Term>) -> Self {
        let mut term = term.into();
        term.set_case(Case::Vocative);
        self.address = Some(term);
        self
    }

    pub fn subject(mut self, term: impl Into<Term>) -> Self {
        self.subject = Some(term.into());
        self
    }

    /// A complement clause in the object position: `Woltku i gubna i goltku u
    /// brekek ko plomem`, *Woltku says that the reject broke the door*. The
    /// complement is a sentence; it is not a noun phrase and takes no case.
    pub fn quote(mut self, quote: Quote) -> Self {
        self.quote = Some(Box::new(quote));
        self
    }

    pub fn object(mut self, term: impl Into<Term>) -> Self {
        self.object = Some(term.into());
        self
    }

    /// A predicate noun phrase: *A is B*, with no copula and no case particle
    /// on the predicate: `Harna i gubna` — the builder is a reject.
    pub fn predicate(mut self, term: impl Into<Term>) -> Self {
        self.predicate = Some(term.into());
        self
    }

    /// A case-marked noun phrase after the object: the dative, ablative,
    /// allative, instrumental, comitative, partitive or causal. Strict SOV
    /// fixes the order — adjuncts never move in front of the object.
    pub fn adjunct(mut self, term: impl Into<Term>) -> Self {
        self.adjuncts.push(term.into());
        self
    }

    /// A modal value before the final predicate: `ki` can, `pi` may, `si` must.
    /// A negative value carries its own `nu`; [`Clause::negated`] negates the
    /// verb instead, so `Must` with `negated` is *must not*.
    pub fn mood(mut self, mood: Mood) -> Self {
        self.mood = Some(mood);
        self
    }

    /// The hedge `pe`, *perhaps*, outside the mood and negation: `pe nu ki`.
    pub fn hedged(mut self) -> Self {
        self.hedged = true;
        self
    }

    pub fn verb(mut self, verb: Verb) -> Self {
        self.verb = Some(verb);
        self
    }

    pub fn negated(mut self) -> Self {
        self.negated = true;
        self
    }

    pub fn question(mut self) -> Self {
        self.question = true;
        self
    }

    /// The clause's words, including its address and question particle, with
    /// no final punctuation. A single clause is a sentence, so this is the
    /// whole of it; [`Sentence`] lifts the address and question to sentence
    /// level.
    pub fn words(&self) -> Result<Vec<String>, PhraseError> {
        self.clause_words(Lexicon::embedded(), true, self.question)
    }

    fn clause_words(
        &self,
        lexicon: &Lexicon,
        with_address: bool,
        with_question: bool,
    ) -> Result<Vec<String>, PhraseError> {
        if self.quote.is_some() {
            if self.object.is_some() || self.predicate.is_some() {
                return Err(PhraseError::QuoteConflict);
            }
            if self.verb.is_none() {
                return Err(PhraseError::QuoteWithoutVerb);
            }
        }
        if (self.mood.is_some() || self.hedged) && self.verb.is_none() && self.predicate.is_none() {
            return Err(PhraseError::OperatorWithoutPredicate);
        }
        if self.hedged
            && self.mood.is_none()
            && self.predicate.is_none()
            && self.verb.as_ref().is_some_and(|verb| verb.tense.is_none())
        {
            return Err(PhraseError::HedgeOnImperative);
        }
        if self.verb.is_none() && self.subject.is_none() && self.predicate.is_none() {
            return Err(PhraseError::Empty);
        }

        let mut words = Vec::new();
        if with_address {
            if let Some(term) = &self.address {
                let mut address = term_words(term, lexicon)?;
                if let Some(last) = address.last_mut() {
                    last.push(',');
                }
                words.extend(address);
            }
        }
        if let Some(term) = &self.subject {
            words.extend(term_words(term, lexicon)?);
        }
        if let Some(quote) = &self.quote {
            words.extend(quote.words_with(lexicon)?);
        }
        if let Some(term) = &self.object {
            words.extend(term_words(term, lexicon)?);
        }
        for term in &self.adjuncts {
            words.extend(term_words(term, lexicon)?);
        }
        if self.hedged {
            words.push("pe".to_string());
        }
        if let Some(mood) = self.mood {
            words.extend(mood.words().iter().map(|word| word.to_string()));
        }
        // A predication has no verb to carry `nu`, so the negation sits before
        // the predicate instead; with a verb it keeps its place before the verb.
        if self.negated && self.verb.is_none() {
            words.push("nu".to_string());
        }
        if let Some(term) = &self.predicate {
            words.extend(predicate_words(term, lexicon)?);
        }
        if self.negated && self.verb.is_some() {
            words.push("nu".to_string());
        }
        if let Some(verb) = &self.verb {
            words.extend(verb_words(verb, lexicon)?);
        }
        if with_question {
            words.push("ke".to_string());
        }
        Ok(words)
    }

    /// Render the clause. Every root, class stem and adjective is checked
    /// against the embedded lexicon, so a malformed phrase fails here rather
    /// than producing something unreadable.
    pub fn render(&self) -> Result<String, PhraseError> {
        let mut words = self.words()?;
        let Some(first) = words.first_mut() else {
            return Err(PhraseError::Empty);
        };
        *first = morphology::capitalize(first);
        Ok(format!("{}.", words.join(" ")))
    }
}

/// A sentence: a chain of clauses joined by connectors, or a conditional — a
/// protasis closed by `se`, followed by its apodosis.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sentence {
    kind: SentenceKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum SentenceKind {
    Clauses(Vec<(Option<Connector>, Clause)>),
    Conditional {
        protasis: Box<Sentence>,
        apodosis: Box<Sentence>,
    },
}

impl Default for SentenceKind {
    fn default() -> Self {
        Self::Clauses(Vec::new())
    }
}

impl Sentence {
    pub fn new(clause: Clause) -> Self {
        Self {
            kind: SentenceKind::Clauses(vec![(None, clause)]),
        }
    }

    pub fn and(self, clause: Clause) -> Self {
        self.join(Connector::And, clause)
    }

    pub fn but(self, clause: Clause) -> Self {
        self.join(Connector::But, clause)
    }

    pub fn or(self, clause: Clause) -> Self {
        self.join(Connector::Or, clause)
    }

    /// A conditional: the receiver is the apodosis, `condition` the protasis.
    /// Calling this on a conditional nests to the right, so
    /// `Z.condition(Y).condition(X)` is *if X, then if Y, Z*.
    pub fn condition(self, condition: Condition) -> Self {
        Self {
            kind: SentenceKind::Conditional {
                protasis: Box::new(condition.sentence),
                apodosis: Box::new(self),
            },
        }
    }

    fn join(self, connector: Connector, clause: Clause) -> Self {
        match self.kind {
            SentenceKind::Clauses(mut members) => {
                members.push((Some(connector), clause));
                Self {
                    kind: SentenceKind::Clauses(members),
                }
            }
            SentenceKind::Conditional { protasis, apodosis } => Self {
                kind: SentenceKind::Conditional {
                    protasis,
                    apodosis: Box::new(apodosis.join(connector, clause)),
                },
            },
        }
    }

    /// The sentence's words, with no final punctuation and no capitalisation.
    /// Used when a sentence is embedded, as a relative clause is.
    pub fn words(&self) -> Result<Vec<String>, PhraseError> {
        self.words_with(Lexicon::embedded())
    }

    /// Render the sentence. The address is the sentence's, so only the first
    /// clause may carry one; `ke` is sentence-final, so only the last clause
    /// may ask the question.
    pub fn render(&self) -> Result<String, PhraseError> {
        let mut words = self.words()?;
        let Some(first) = words.first_mut() else {
            return Err(PhraseError::Empty);
        };
        *first = morphology::capitalize(first);
        Ok(format!("{}.", words.join(" ")))
    }

    fn words_with(&self, lexicon: &Lexicon) -> Result<Vec<String>, PhraseError> {
        match &self.kind {
            SentenceKind::Clauses(members) => Self::clause_words(members, lexicon),
            SentenceKind::Conditional { protasis, apodosis } => {
                let mut words = protasis.words_with(lexicon)?;
                words.push("se".to_string());
                words.extend(apodosis.words_with(lexicon)?);
                Ok(words)
            }
        }
    }

    fn clause_words(
        members: &[(Option<Connector>, Clause)],
        lexicon: &Lexicon,
    ) -> Result<Vec<String>, PhraseError> {
        if members.is_empty() {
            return Err(PhraseError::Empty);
        }
        let last = members.len() - 1;
        let mut words = Vec::new();
        for (index, (connector, clause)) in members.iter().enumerate() {
            if let Some(connector) = connector {
                words.push(connector.word().to_string());
            }
            if index > 0 && clause.address.is_some() {
                return Err(PhraseError::AddressNotFirst);
            }
            if index < last && clause.question {
                return Err(PhraseError::QuestionNotFinal);
            }
            words.extend(clause.clause_words(
                lexicon,
                index == 0,
                index == last && clause.question,
            )?);
        }
        Ok(words)
    }

    /// Every clause in the sentence, including the clauses of a conditional's
    /// protasis and apodosis. Used by the embedded-clause wrappers to validate
    /// the whole tree.
    fn clauses(&self) -> Vec<&Clause> {
        match &self.kind {
            SentenceKind::Clauses(members) => members.iter().map(|(_, clause)| clause).collect(),
            SentenceKind::Conditional { protasis, apodosis } => {
                let mut clauses = protasis.clauses();
                clauses.extend(apodosis.clauses());
                clauses
            }
        }
    }

    fn is_empty(&self) -> bool {
        self.clauses().is_empty()
    }
}

/// A relative clause: a sentence used as a modifier of the noun phrase that
/// follows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relative {
    sentence: Sentence,
}

impl Relative {
    /// A relative clause. Every clause must be declarative — no address and no
    /// question — and carry a verb or a predicate, because a relative modifies
    /// a head rather than standing as a sentence.
    pub fn new(sentence: Sentence) -> Result<Self, PhraseError> {
        if sentence.is_empty() {
            return Err(PhraseError::RelativeIncomplete);
        }
        for clause in sentence.clauses() {
            if clause.address.is_some() || clause.question {
                return Err(PhraseError::RelativeNotDeclarative);
            }
            if clause.verb.is_none() && clause.predicate.is_none() {
                return Err(PhraseError::RelativeIncomplete);
            }
        }
        Ok(Self { sentence })
    }

    /// The clause's words followed by the marker `ʃ`.
    pub fn words(&self) -> Result<Vec<String>, PhraseError> {
        self.words_with(Lexicon::embedded())
    }

    fn words_with(&self, lexicon: &Lexicon) -> Result<Vec<String>, PhraseError> {
        let mut words = self.sentence.words_with(lexicon)?;
        words.push(orthography::MARKER.to_string());
        Ok(words)
    }
}

/// A complement clause: a sentence used as the object of a verb of speaking or
/// thinking.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quote {
    sentence: Sentence,
}

impl Quote {
    /// A complement clause. It must be non-empty, and every clause must carry a
    /// verb or a predicate. Unlike a relative, it is a sentence, so an address
    /// or a question is allowed inside it.
    pub fn new(sentence: Sentence) -> Result<Self, PhraseError> {
        if sentence.is_empty() {
            return Err(PhraseError::QuoteIncomplete);
        }
        for clause in sentence.clauses() {
            if clause.verb.is_none() && clause.predicate.is_none() {
                return Err(PhraseError::QuoteIncomplete);
            }
        }
        Ok(Self { sentence })
    }

    /// The clause's words followed by `ko`.
    pub fn words(&self) -> Result<Vec<String>, PhraseError> {
        self.words_with(Lexicon::embedded())
    }

    fn words_with(&self, lexicon: &Lexicon) -> Result<Vec<String>, PhraseError> {
        let mut words = self.sentence.words_with(lexicon)?;
        words.push("ko".to_string());
        Ok(words)
    }
}

/// A conditional protasis: a sentence closed by `se` and followed by its
/// apodosis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Condition {
    sentence: Sentence,
}

impl Condition {
    /// A conditional protasis. It must be non-empty, every clause must carry a
    /// verb or a predicate, and it may not ask a question. An address is
    /// allowed.
    pub fn new(sentence: Sentence) -> Result<Self, PhraseError> {
        if sentence.is_empty() {
            return Err(PhraseError::ConditionIncomplete);
        }
        for clause in sentence.clauses() {
            if clause.question {
                return Err(PhraseError::ConditionNotDeclarative);
            }
            if clause.verb.is_none() && clause.predicate.is_none() {
                return Err(PhraseError::ConditionIncomplete);
            }
        }
        Ok(Self { sentence })
    }

    /// The protasis's words followed by `se`.
    pub fn words(&self) -> Result<Vec<String>, PhraseError> {
        self.words_with(Lexicon::embedded())
    }

    fn words_with(&self, lexicon: &Lexicon) -> Result<Vec<String>, PhraseError> {
        let mut words = self.sentence.words_with(lexicon)?;
        words.push("se".to_string());
        Ok(words)
    }
}

fn term_words(term: &Term, lexicon: &Lexicon) -> Result<Vec<String>, PhraseError> {
    member_words(term, lexicon, true)
}

fn predicate_words(term: &Term, lexicon: &Lexicon) -> Result<Vec<String>, PhraseError> {
    member_words(term, lexicon, false)
}

fn member_words(
    term: &Term,
    lexicon: &Lexicon,
    with_case: bool,
) -> Result<Vec<String>, PhraseError> {
    match term {
        Term::Noun(noun) => noun_phrase_words(noun, lexicon, with_case),
        Term::Pronoun(pronoun) => {
            let mut words = vec![pronoun.surface()];
            if with_case {
                words.push(pronoun.case.particle().to_string());
            }
            Ok(words)
        }
        Term::Group(group) => group_words(group, lexicon, with_case),
    }
}

fn group_words(
    group: &Group,
    lexicon: &Lexicon,
    with_case: bool,
) -> Result<Vec<String>, PhraseError> {
    let mut words = Vec::new();
    let last = group.members.len().saturating_sub(1);
    for (index, (connector, term)) in group.members.iter().enumerate() {
        if let Some(connector) = connector {
            words.push(connector.word().to_string());
        }
        let member_with_case = with_case && index == last;
        words.extend(member_words(term, lexicon, member_with_case)?);
    }
    Ok(words)
}

fn noun_phrase_words(
    noun: &Noun,
    lexicon: &Lexicon,
    with_case: bool,
) -> Result<Vec<String>, PhraseError> {
    let base = if let Some(root) = lexicon.find_root(&noun.root) {
        if !is_word_root(root) {
            return Err(PhraseError::WrongClass {
                root: root.id.clone(),
                expected: "a common root",
            });
        }
        Base::Word(root)
    } else if let Some(stem) = lexicon
        .name_roots
        .iter()
        .find(|stem| stem.as_str() == noun.root.as_str())
    {
        if !noun.proper {
            return Err(PhraseError::NotAWord(noun.root.clone()));
        }
        Base::Name(stem)
    } else {
        return Err(PhraseError::UnknownRoot(noun.root.clone()));
    };

    let filed = noun.class.is_some();
    let mut word = match &noun.class {
        Some(class) => {
            let affix = lexicon
                .affixes_with_role("token_filing")
                .find(|affix| affix.id == *class)
                .ok_or_else(|| PhraseError::UnknownClass(class.clone()))?;
            match base {
                Base::Word(root) => morphology::suffix(root, affix),
                Base::Name(stem) => morphology::suffix_str(stem, affix),
            }
        }
        None => match base {
            Base::Word(root) => root.id.clone(),
            Base::Name(stem) => stem.to_string(),
        },
    };
    if filed && noun.plural {
        word.push('n');
    }
    if noun.proper {
        word = morphology::capitalize(&word);
    }
    if filed && !validate::is_valid(&morphology::capitalize(&word)) {
        return Err(PhraseError::Unrenderable(word));
    }

    let mut words = Vec::with_capacity(4);
    if let Some(relative) = &noun.relative {
        words.extend(relative.words_with(lexicon)?);
    }
    if let Some(possessor) = &noun.possessor {
        words.extend(term_words(possessor, lexicon)?);
    }
    if let Some(numeral) = noun.numeral {
        words.extend(
            numeral
                .quantity()
                .split_whitespace()
                .map(|word| word.to_string()),
        );
    }
    if let Some(adjective) = &noun.adjective {
        let adjective_root = find_root(lexicon, adjective)?;
        if adjective_root.class != RootClass::Quality {
            return Err(PhraseError::WrongClass {
                root: adjective_root.id.clone(),
                expected: "a quality root",
            });
        }
        let id = &adjective_root.id;
        words.push(format!("{id}sk"));
    }
    words.push(word);
    if with_case {
        words.push(noun.case.particle().to_string());
    }
    Ok(words)
}

fn verb_words(verb: &Verb, lexicon: &Lexicon) -> Result<Vec<String>, PhraseError> {
    let root = find_root(lexicon, &verb.root)?;
    if !matches!(root.class, RootClass::Action | RootClass::Quality) {
        return Err(PhraseError::WrongClass {
            root: root.id.clone(),
            expected: "an action or quality root",
        });
    }

    let mut word = root.id.clone();
    if let Some(tense) = verb.tense {
        word.push_str(tense.suffix());
    }
    if verb.sentient_object {
        word.push_str("in");
    }
    Ok(vec![word])
}

fn find_root<'a>(lexicon: &'a Lexicon, id: &str) -> Result<&'a Root, PhraseError> {
    lexicon
        .find_root(id)
        .ok_or_else(|| PhraseError::UnknownRoot(id.to_string()))
}

fn is_word_root(root: &Root) -> bool {
    match root.register {
        Register::Common => root.roles.iter().any(|role| role == "root"),
        Register::Lore => true,
        _ => false,
    }
}

/// What a noun phrase is built on: a word, or a name-only stem.
enum Base<'a> {
    Word(&'a crate::lexicon::Root),
    Name(&'a str),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PhraseError {
    /// The root is not in the lexicon.
    UnknownRoot(String),
    /// The class stem is not one of the filing stems.
    UnknownClass(String),
    /// A name-only stem used as a common noun. Names are not words.
    NotAWord(String),
    /// A question particle on a clause that is not the last of a sentence.
    QuestionNotFinal,
    /// An address on a clause that is not the first of a sentence.
    AddressNotFirst,
    /// The root exists but belongs to the wrong class for this slot.
    WrongClass {
        root: String,
        expected: &'static str,
    },
    /// The assembled word does not pass the naming gate.
    Unrenderable(String),
    /// A clause needs at least a subject, a predicate or a verb.
    Empty,
    /// A relative clause may not carry an address or ask a question.
    RelativeNotDeclarative,
    /// A relative clause needs a verb or a predicate.
    RelativeIncomplete,
    /// A complement clause needs a verb or a predicate in every clause.
    QuoteIncomplete,
    /// A clause with a complement may not also carry an object or a predicate.
    QuoteConflict,
    /// A clause with a complement needs a verb.
    QuoteWithoutVerb,
    /// A mood or hedge needs a verb or a predicate.
    OperatorWithoutPredicate,
    /// A hedge needs a finite clause, not an imperative.
    HedgeOnImperative,
    /// A conditional protasis needs a verb or a predicate.
    ConditionIncomplete,
    /// A conditional protasis may not ask a question.
    ConditionNotDeclarative,
}

impl fmt::Display for PhraseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownRoot(id) => write!(f, "`{id}` is not a Perpish root"),
            Self::UnknownClass(id) => write!(f, "`{id}` is not a filing class"),
            Self::NotAWord(name) => write!(f, "`{name}` is a name, not a word"),
            Self::QuestionNotFinal => {
                write!(
                    f,
                    "only the final clause of a sentence may ask the question"
                )
            }
            Self::AddressNotFirst => {
                write!(
                    f,
                    "only the first clause of a sentence may carry an address"
                )
            }
            Self::WrongClass { root, expected } => {
                write!(f, "`{root}` is not {expected}")
            }
            Self::Unrenderable(word) => write!(f, "`{word}` is not a legal Perpish name"),
            Self::Empty => write!(f, "a clause needs a subject, a predicate or a verb"),
            Self::RelativeNotDeclarative => {
                write!(
                    f,
                    "a relative clause may not carry an address or a question"
                )
            }
            Self::RelativeIncomplete => {
                write!(f, "a relative clause needs a verb or a predicate")
            }
            Self::QuoteIncomplete => {
                write!(f, "a complement clause needs a verb or a predicate")
            }
            Self::QuoteConflict => {
                write!(
                    f,
                    "a clause with a complement may not also carry an object or a predicate"
                )
            }
            Self::QuoteWithoutVerb => {
                write!(f, "a clause with a complement needs a verb")
            }
            Self::OperatorWithoutPredicate => {
                write!(f, "a mood or hedge needs a verb or a predicate")
            }
            Self::HedgeOnImperative => {
                write!(f, "a hedge needs a finite clause, not an imperative")
            }
            Self::ConditionIncomplete => {
                write!(f, "a conditional protasis needs a verb or a predicate")
            }
            Self::ConditionNotDeclarative => {
                write!(f, "a conditional protasis may not ask a question")
            }
        }
    }
}

impl std::error::Error for PhraseError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_simple_clause_renders() {
        let sentence = Clause::new()
            .subject(Noun::new("harn", "na").case(Case::Nominative))
            .object(Noun::new("mok", "na").case(Case::Accusative))
            .verb(Verb::new("trok").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Harna i mokna u trokem.");
    }

    #[test]
    fn an_implicit_subject_is_allowed() {
        let sentence = Clause::new()
            .object(Noun::new("mok", "na").case(Case::Accusative))
            .verb(Verb::new("trok").tense(Tense::Past))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Mokna u trokek.");
    }

    #[test]
    fn negation_sits_before_the_verb() {
        let sentence = Clause::new()
            .subject(Noun::new("gub", "na").case(Case::Nominative))
            .verb(Verb::new("tesk").tense(Tense::Present))
            .negated()
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Gubna i nu teskem.");
    }

    #[test]
    fn a_question_takes_ke() {
        let sentence = Clause::new()
            .subject(Noun::new("harn", "na").case(Case::Nominative))
            .verb(Verb::new("trok").tense(Tense::Present))
            .question()
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Harna i trokem ke.");
    }

    #[test]
    fn a_sentient_object_adds_in() {
        let sentence = Clause::new()
            .subject(Noun::new("dril", "ku").case(Case::Nominative))
            .object(Noun::new("gub", "na").case(Case::Accusative))
            .verb(Verb::new("brek").tense(Tense::Past).sentient_object())
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Drilku i gubna u brekekin.");
    }

    #[test]
    fn an_imperative_verb_is_bare() {
        let sentence = Clause::new()
            .verb(Verb::new("trok"))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Trok.");
    }

    #[test]
    fn an_adjective_precedes_its_noun() {
        let sentence = Clause::new()
            .subject(
                Noun::new("harn", "na")
                    .adjective("glim")
                    .case(Case::Nominative),
            )
            .verb(Verb::new("flon").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Glimsk harna i flonem.");
    }

    #[test]
    fn plurals_sit_between_the_class_and_the_case() {
        let sentence = Clause::new()
            .subject(Noun::new("harn", "na").plural().case(Case::Nominative))
            .verb(Verb::new("flon").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Harnan i flonem.");
    }

    #[test]
    fn an_unknown_root_is_refused() {
        let error = Clause::new()
            .verb(Verb::new("zzzz").tense(Tense::Present))
            .render()
            .expect_err("unknown root");
        assert_eq!(error, PhraseError::UnknownRoot("zzzz".to_string()));
    }

    #[test]
    fn a_predicate_noun_is_bare() {
        let sentence = Clause::new()
            .subject(Noun::new("harn", "na"))
            .predicate(Noun::new("gub", "na"))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Harna i gubna.");
    }

    #[test]
    fn a_predication_can_stand_without_a_subject() {
        let sentence = Clause::new()
            .predicate(Noun::new("mok", "na"))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Mokna.");
    }

    #[test]
    fn a_negated_predication_puts_nu_before_the_predicate() {
        let sentence = Clause::new()
            .subject(Noun::new("mok", "na"))
            .predicate(Noun::new("gont", "na"))
            .negated()
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Mokna i nu gontna.");
    }

    #[test]
    fn a_quality_root_is_a_stative_verb() {
        let sentence = Clause::new()
            .subject(Noun::new("gub", "na"))
            .verb(Verb::new("zilm").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Gubna i zilmem.");
    }

    #[test]
    fn a_vocative_leads_the_clause() {
        let sentence = Clause::new()
            .address(Noun::low_name("wolt"))
            .subject(Pronoun::you())
            .object(Pronoun::i().case(Case::Accusative))
            .verb(Verb::new("kund").tense(Tense::Present).sentient_object())
            .question()
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Wolt ya, vu i va u kundemin ke.");
    }

    #[test]
    fn a_numeral_precedes_its_noun() {
        let sentence = Clause::new()
            .subject(Pronoun::i())
            .object(
                Noun::new("mok", "na")
                    .numeral(Numeral::new(21))
                    .plural()
                    .case(Case::Accusative),
            )
            .verb(Verb::new("kapt").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Va i tav dun pik moknan u kaptem.");
    }

    #[test]
    fn a_coordinated_subject_takes_its_case_on_the_last_conjunct() {
        let sentence = Clause::new()
            .subject(Group::new(Noun::name("wolt", "ku")).and(Noun::name("splek", "kanu")))
            .object(Noun::new("mok", "na").plural().case(Case::Accusative))
            .verb(Verb::new("kapt").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku ka Splekanu i moknan u kaptem.");
    }

    #[test]
    fn a_coordinated_object_takes_its_case_on_the_last_conjunct() {
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .object(
                Group::new(Noun::new("mok", "na"))
                    .and(Noun::new("golt", "ku"))
                    .case(Case::Accusative),
            )
            .verb(Verb::new("huld").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku i mokna ka goltku u huldem.");
    }

    #[test]
    fn a_chain_of_three_carries_the_case_once() {
        let sentence = Clause::new()
            .subject(
                Group::new(Noun::name("wolt", "ku"))
                    .and(Noun::name("splek", "kanu"))
                    .and(Noun::name("dril", "ku")),
            )
            .object(Noun::new("mok", "na").plural().case(Case::Accusative))
            .verb(Verb::new("kapt").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku ka Splekanu ka Drilku i moknan u kaptem.");
    }

    #[test]
    fn a_pronoun_in_a_group_stands_bare_when_not_final() {
        let sentence = Clause::new()
            .subject(Group::new(Pronoun::i()).and(Noun::name("wolt", "ku")))
            .object(Noun::new("mok", "na").plural().case(Case::Accusative))
            .verb(Verb::new("kapt").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Va ka Woltku i moknan u kaptem.");
    }

    #[test]
    fn mixed_connectors_read_left_to_right() {
        let sentence = Clause::new()
            .subject(Pronoun::i())
            .object(
                Group::new(Noun::low("mok"))
                    .and(Noun::low("golt"))
                    .or(Noun::low("vult"))
                    .case(Case::Accusative),
            )
            .verb(Verb::new("lusp").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Va i mok ka golt po vult u luspem.");
    }

    #[test]
    fn a_coordinated_possessor_takes_the_genitive_once() {
        let sentence = Clause::new()
            .subject(Pronoun::i())
            .object(
                Noun::new("mok", "na")
                    .possessor(
                        Group::new(Noun::name("wolt", "ku")).and(Noun::name("splek", "kanu")),
                    )
                    .plural()
                    .case(Case::Accusative),
            )
            .verb(Verb::new("kapt").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Va i Woltku ka Splekanu a moknan u kaptem.");
    }

    #[test]
    fn two_clauses_join_with_one_period() {
        let first = Clause::new()
            .subject(Noun::new("vot", "ku"))
            .verb(Verb::new("sprok").tense(Tense::Present));
        let second = Clause::new()
            .subject(Noun::name("splek", "kanu"))
            .verb(Verb::new("plen").tense(Tense::Past));
        let sentence = Sentence::new(first).and(second);
        assert_eq!(
            sentence.render().expect("a sentence"),
            "Votku i sprokem ka Splekanu i plenek."
        );
    }

    #[test]
    fn negation_is_local_to_its_clause() {
        let first = Clause::new()
            .subject(Noun::new("vot", "ku"))
            .verb(Verb::new("sprok").tense(Tense::Present))
            .negated();
        let second = Clause::new()
            .subject(Noun::name("splek", "kanu"))
            .verb(Verb::new("plen").tense(Tense::Past));
        let sentence = Sentence::new(first).and(second);
        assert_eq!(
            sentence.render().expect("a sentence"),
            "Votku i nu sprokem ka Splekanu i plenek."
        );
    }

    #[test]
    fn a_question_scopes_over_the_whole_sentence() {
        let first = Clause::new()
            .subject(Noun::new("vot", "ku"))
            .verb(Verb::new("sprok").tense(Tense::Present));
        let second = Clause::new()
            .subject(Noun::name("splek", "kanu"))
            .verb(Verb::new("plen").tense(Tense::Past))
            .question();
        let sentence = Sentence::new(first).and(second);
        assert_eq!(
            sentence.render().expect("a sentence"),
            "Votku i sprokem ka Splekanu i plenek ke."
        );
    }

    #[test]
    fn a_non_final_question_is_refused() {
        let first = Clause::new()
            .subject(Noun::new("vot", "ku"))
            .verb(Verb::new("sprok").tense(Tense::Present))
            .question();
        let second = Clause::new()
            .subject(Noun::name("splek", "kanu"))
            .verb(Verb::new("plen").tense(Tense::Present));
        let error = Sentence::new(first)
            .and(second)
            .render()
            .expect_err("a misplaced question");
        assert_eq!(error, PhraseError::QuestionNotFinal);
    }

    #[test]
    fn an_address_must_lead_the_sentence() {
        let first = Clause::new()
            .subject(Noun::new("vot", "ku"))
            .verb(Verb::new("sprok").tense(Tense::Present));
        let second = Clause::new()
            .address(Noun::low_name("wolt"))
            .subject(Pronoun::you())
            .verb(Verb::new("plen").tense(Tense::Present));
        let error = Sentence::new(first)
            .and(second)
            .render()
            .expect_err("a misplaced address");
        assert_eq!(error, PhraseError::AddressNotFirst);
    }

    #[test]
    fn a_shared_subject_may_be_omitted() {
        let first = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .verb(Verb::new("sprok").tense(Tense::Past));
        let second = Clause::new().verb(Verb::new("plen").tense(Tense::Past));
        let sentence = Sentence::new(first).and(second);
        assert_eq!(
            sentence.render().expect("a sentence"),
            "Woltku i sprokek ka plenek."
        );
    }

    #[test]
    fn an_alternative_question_takes_ke_at_the_end() {
        let first = Clause::new()
            .subject(Pronoun::you())
            .object(Noun::new("mok", "na").plural().case(Case::Accusative))
            .verb(Verb::new("huld").tense(Tense::Present));
        let second = Clause::new()
            .subject(Pronoun::you())
            .object(Pronoun::it().plural().case(Case::Accusative))
            .verb(Verb::new("huld").tense(Tense::Present))
            .negated()
            .question();
        let sentence = Sentence::new(first).or(second);
        assert_eq!(
            sentence.render().expect("a sentence"),
            "Vu i moknan u huldem po vu i von u nu huldem ke."
        );
    }

    #[test]
    fn a_single_clause_sentence_renders_the_same() {
        let clause = Clause::new()
            .subject(Noun::new("vot", "ku"))
            .verb(Verb::new("sprok").tense(Tense::Present));
        let expected = clause.render().expect("a clause");
        assert_eq!(
            Sentence::new(clause).render().expect("a sentence"),
            expected
        );
    }

    #[test]
    fn a_non_verb_root_cannot_be_a_verb() {
        let error = Clause::new()
            .verb(Verb::new("vek").tense(Tense::Present))
            .render()
            .expect_err("wrong class");
        assert_eq!(
            error,
            PhraseError::WrongClass {
                root: "vek".to_string(),
                expected: "an action or quality root"
            }
        );
    }

    #[test]
    fn a_class_stem_must_be_a_filing_stem() {
        let error = Clause::new()
            .subject(Noun::new("harn", "duff").case(Case::Nominative))
            .render()
            .expect_err("not a filing stem");
        assert_eq!(error, PhraseError::UnknownClass("duff".to_string()));
    }

    #[test]
    fn an_empty_clause_is_refused() {
        assert_eq!(Clause::new().render(), Err(PhraseError::Empty));
    }

    #[test]
    fn a_pronoun_subject_takes_the_case_particle() {
        let sentence = Clause::new()
            .subject(Pronoun::i())
            .verb(Verb::new("trok").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Va i trokem.");
    }

    #[test]
    fn a_pronoun_object_is_marked_accusative() {
        let sentence = Clause::new()
            .subject(Pronoun::i())
            .object(Pronoun::you().case(Case::Accusative))
            .verb(Verb::new("kund").tense(Tense::Present).sentient_object())
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Va i vu u kundemin.");
    }

    #[test]
    fn a_plural_pronoun_takes_n() {
        let sentence = Clause::new()
            .subject(Pronoun::they().plural())
            .verb(Verb::new("bost").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Ven i bostem.");
    }

    #[test]
    fn a_low_noun_is_a_bare_root() {
        let sentence = Clause::new()
            .subject(Pronoun::i())
            .object(Noun::low("mok").case(Case::Accusative))
            .verb(Verb::new("huld").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Va i mok u huldem.");
    }

    #[test]
    fn a_low_name_is_capitalised() {
        let sentence = Clause::new()
            .subject(Pronoun::i())
            .adjunct(Noun::low_name("wolt").case(Case::Dative))
            .verb(Verb::new("tesk").tense(Tense::Future))
            .negated()
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Va i Wolt e nu teskun.");
    }

    #[test]
    fn a_low_noun_takes_no_plural_marker() {
        let sentence = Clause::new()
            .subject(Pronoun::i())
            .object(Noun::low("mok").plural().case(Case::Accusative))
            .verb(Verb::new("huld").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Va i mok u huldem.");
    }

    #[test]
    fn a_name_root_is_a_name_not_a_word() {
        let sentence = Clause::new()
            .subject(Noun::low_name("vaktik"))
            .verb(Verb::new("plen").tense(Tense::Past))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Vaktik i plenek.");
    }

    #[test]
    fn a_name_root_cannot_be_a_common_noun() {
        let error = Clause::new()
            .subject(Noun::low("vaktik"))
            .verb(Verb::new("plen").tense(Tense::Past))
            .render()
            .expect_err("not a word");
        assert_eq!(error, PhraseError::NotAWord("vaktik".to_string()));
    }

    #[test]
    fn a_name_root_takes_a_filing_stem() {
        let sentence = Clause::new()
            .subject(Noun::name("vaktik", "ku"))
            .verb(Verb::new("plen").tense(Tense::Past))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Vaktiku i plenek.");
    }

    #[test]
    fn a_name_is_capitalised_mid_clause() {
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .object(Noun::name("splek", "kanu").case(Case::Accusative))
            .verb(Verb::new("glot").tense(Tense::Present).sentient_object())
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku i Splekanu u glotemin.");
    }

    #[test]
    fn a_name_possessor_is_capitalised() {
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .object(
                Noun::new("mok", "na")
                    .possessor(Noun::name("splek", "kanu"))
                    .plural()
                    .case(Case::Accusative),
            )
            .verb(Verb::new("kapt").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku i Splekanu a moknan u kaptem.");
    }

    #[test]
    fn a_possessor_precedes_its_head_in_the_genitive() {
        let sentence = Clause::new()
            .subject(Noun::new("wolt", "ku").case(Case::Nominative))
            .object(
                Noun::new("mok", "na")
                    .possessor(Noun::new("splek", "kanu"))
                    .case(Case::Accusative),
            )
            .verb(Verb::new("huld").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku i splekanu a mokna u huldem.");
    }

    #[test]
    fn a_pronoun_possessor_takes_the_genitive() {
        let sentence = Clause::new()
            .subject(Pronoun::i())
            .object(
                Noun::new("mok", "na")
                    .possessor(Pronoun::i())
                    .case(Case::Accusative),
            )
            .verb(Verb::new("huld").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Va i va a mokna u huldem.");
    }

    #[test]
    fn an_adjunct_follows_the_object() {
        let sentence = Clause::new()
            .subject(Noun::new("splek", "kanu").case(Case::Nominative))
            .object(Noun::new("golt", "ku").case(Case::Accusative))
            .adjunct(Noun::new("halp", "na").case(Case::Instrumental))
            .verb(Verb::new("brek").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Splekanu i goltku u halpna pa brekem.");
    }

    #[test]
    fn canonical_orthography_is_space_separated() {
        let clause = Clause::new()
            .subject(Noun::new("splek", "kanu").case(Case::Nominative))
            .object(Noun::new("golt", "ku").case(Case::Accusative))
            .adjunct(Noun::new("halp", "na").case(Case::Instrumental))
            .verb(Verb::new("brek").tense(Tense::Present));

        let sentence = clause.render().expect("a clause");
        assert!(!sentence.contains('-'), "{sentence}");
        assert!(!sentence.contains("  "), "{sentence}");
        assert_eq!(
            sentence.split(' ').count(),
            clause.words().expect("words").len(),
            "{sentence}"
        );
    }

    fn relative(clause: Clause) -> Relative {
        Relative::new(Sentence::new(clause)).expect("a relative")
    }

    #[test]
    fn a_subject_relative_precedes_its_head() {
        let relative = relative(
            Clause::new()
                .object(Noun::new("golt", "ku").case(Case::Accusative))
                .verb(Verb::new("brek").tense(Tense::Past)),
        );
        let sentence = Clause::new()
            .subject(Noun::new("gub", "na").relative(relative))
            .verb(Verb::new("plen").tense(Tense::Past))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Goltku u brekek ʃ gubna i plenek.");
    }

    #[test]
    fn an_object_relative_keeps_the_heads_case_outside() {
        let relative = relative(
            Clause::new()
                .subject(Noun::new("gub", "na").case(Case::Nominative))
                .verb(Verb::new("brek").tense(Tense::Past)),
        );
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .object(
                Noun::new("golt", "ku")
                    .relative(relative)
                    .case(Case::Accusative),
            )
            .verb(Verb::new("huld").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku i gubna i brekek ʃ goltku u huldem.");
    }

    #[test]
    fn a_locative_relative_infers_the_gap() {
        let relative = relative(
            Clause::new()
                .subject(Noun::new("gub", "na").case(Case::Nominative))
                .verb(Verb::new("bost").tense(Tense::Present)),
        );
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .adjunct(
                Noun::new("vult", "ku")
                    .relative(relative)
                    .case(Case::Locative),
            )
            .verb(Verb::new("plen").tense(Tense::Past))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku i gubna i bostem ʃ vultku o plenek.");
    }

    #[test]
    fn a_predicate_relative_has_no_copula() {
        let relative = relative(Clause::new().predicate(Noun::new("gub", "na")));
        let sentence = Clause::new()
            .subject(Noun::name("splek", "kanu").relative(relative))
            .verb(Verb::new("plen").tense(Tense::Past))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Gubna ʃ Splekanu i plenek.");
    }

    #[test]
    fn a_negated_relative_keeps_nu_inside() {
        let relative = relative(
            Clause::new()
                .object(Noun::new("golt", "ku").case(Case::Accusative))
                .negated()
                .verb(Verb::new("brek").tense(Tense::Past)),
        );
        let sentence = Clause::new()
            .subject(Noun::new("gub", "na").relative(relative))
            .verb(Verb::new("plen").tense(Tense::Past))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Goltku u nu brekek ʃ gubna i plenek.");
    }

    #[test]
    fn a_coordinated_relative_is_closed_by_one_marker() {
        let first = Clause::new()
            .object(Noun::new("golt", "ku").case(Case::Accusative))
            .verb(Verb::new("brek").tense(Tense::Past));
        let second = Clause::new().verb(Verb::new("huld").tense(Tense::Present));
        let relative = Relative::new(Sentence::new(first).and(second)).expect("a relative");
        let sentence = Clause::new()
            .subject(Noun::new("gub", "na").relative(relative))
            .verb(Verb::new("plen").tense(Tense::Past))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Goltku u brekek ka huldem ʃ gubna i plenek.");
    }

    #[test]
    fn the_relative_is_the_outermost_modifier() {
        let relative = relative(
            Clause::new()
                .object(Noun::new("golt", "ku").case(Case::Accusative))
                .verb(Verb::new("brek").tense(Tense::Past)),
        );
        let sentence = Clause::new()
            .object(
                Noun::new("gub", "na")
                    .relative(relative)
                    .numeral(Numeral::new(3))
                    .adjective("glim")
                    .plural()
                    .case(Case::Accusative),
            )
            .verb(Verb::new("glot").tense(Tense::Present).sentient_object())
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Goltku u brekek ʃ skop glimsk gubnan u glotemin.");
    }

    #[test]
    fn a_relative_can_nest_inside_a_relative() {
        let inner = relative(
            Clause::new()
                .subject(Noun::name("splek", "kanu"))
                .verb(Verb::new("brek").tense(Tense::Past)),
        );
        let door = Noun::new("golt", "ku")
            .relative(inner)
            .case(Case::Accusative);
        let outer = relative(
            Clause::new()
                .object(door)
                .verb(Verb::new("huld").tense(Tense::Present)),
        );
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .object(
                Noun::new("gub", "na")
                    .relative(outer)
                    .case(Case::Accusative),
            )
            .verb(Verb::new("glot").tense(Tense::Present).sentient_object())
            .render()
            .expect("a clause");
        assert_eq!(
            sentence,
            "Woltku i Splekanu i brekek ʃ goltku u huldem ʃ gubna u glotemin."
        );
    }

    #[test]
    fn a_relative_ends_in_the_marker_word() {
        let relative = relative(Clause::new().verb(Verb::new("plen").tense(Tense::Past)));
        assert_eq!(
            relative.words().expect("words").last().map(String::as_str),
            Some(orthography::MARKER)
        );
    }

    #[test]
    fn a_relative_refuses_an_address() {
        let clause = Clause::new()
            .address(Noun::name("wolt", "ku"))
            .verb(Verb::new("plen").tense(Tense::Past));
        assert_eq!(
            Relative::new(Sentence::new(clause)),
            Err(PhraseError::RelativeNotDeclarative)
        );
    }

    #[test]
    fn a_relative_refuses_a_question() {
        let clause = Clause::new()
            .verb(Verb::new("plen").tense(Tense::Past))
            .question();
        assert_eq!(
            Relative::new(Sentence::new(clause)),
            Err(PhraseError::RelativeNotDeclarative)
        );
    }

    #[test]
    fn a_relative_needs_a_predicate() {
        let clause = Clause::new().subject(Noun::new("gub", "na"));
        assert_eq!(
            Relative::new(Sentence::new(clause)),
            Err(PhraseError::RelativeIncomplete)
        );
    }

    #[test]
    fn an_empty_relative_is_incomplete() {
        assert_eq!(
            Relative::new(Sentence::default()),
            Err(PhraseError::RelativeIncomplete)
        );
    }

    fn complement(clause: Clause) -> Quote {
        Quote::new(Sentence::new(clause)).expect("a complement")
    }

    #[test]
    fn a_complement_precedes_the_saying_verb() {
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .quote(complement(
                Clause::new()
                    .subject(Noun::new("gub", "na"))
                    .object(Noun::new("golt", "ku").case(Case::Accusative))
                    .verb(Verb::new("brek").tense(Tense::Past)),
            ))
            .verb(Verb::new("plom").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku i gubna i goltku u brekek ko plomem.");
    }

    #[test]
    fn a_complement_question_keeps_ke_inside() {
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .quote(complement(
                Clause::new()
                    .subject(Noun::new("golt", "ku"))
                    .verb(Verb::new("brek").tense(Tense::Past))
                    .question(),
            ))
            .verb(Verb::new("klev").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku i goltku i brekek ke ko klevem.");
    }

    #[test]
    fn a_recipient_follows_the_complement() {
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .quote(complement(
                Clause::new()
                    .subject(Noun::new("golt", "ku"))
                    .verb(Verb::new("brek").tense(Tense::Past)),
            ))
            .adjunct(Noun::name("splek", "kanu").case(Case::Dative))
            .verb(Verb::new("skolt").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku i goltku i brekek ko Splekanu e skoltem.");
    }

    #[test]
    fn matrix_negation_sits_before_the_saying_verb() {
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .quote(complement(
                Clause::new()
                    .subject(Noun::new("gub", "na"))
                    .object(Noun::new("golt", "ku").case(Case::Accusative))
                    .verb(Verb::new("brek").tense(Tense::Past)),
            ))
            .negated()
            .verb(Verb::new("plom").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku i gubna i goltku u brekek ko nu plomem.");
    }

    #[test]
    fn a_coordinated_complement_closes_once() {
        let first = Clause::new()
            .subject(Noun::new("golt", "ku"))
            .verb(Verb::new("brek").tense(Tense::Past));
        let second = Clause::new()
            .subject(Noun::new("gub", "na"))
            .verb(Verb::new("plen").tense(Tense::Past));
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .quote(Quote::new(Sentence::new(first).and(second)).expect("a complement"))
            .verb(Verb::new("plom").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(
            sentence,
            "Woltku i goltku i brekek ka gubna i plenek ko plomem."
        );
    }

    #[test]
    fn a_complement_can_nest_inside_a_complement() {
        let inner = complement(
            Clause::new()
                .subject(Noun::new("golt", "ku"))
                .verb(Verb::new("brek").tense(Tense::Past)),
        );
        let middle = complement(
            Clause::new()
                .subject(Noun::name("splek", "kanu"))
                .quote(inner)
                .verb(Verb::new("plom").tense(Tense::Present)),
        );
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .quote(middle)
            .verb(Verb::new("muld").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(
            sentence,
            "Woltku i Splekanu i goltku i brekek ko plomem ko muldem."
        );
    }

    #[test]
    fn pronouns_choose_direct_or_indirect_reading() {
        let direct = Clause::new()
            .subject(Pronoun::i())
            .verb(Verb::new("tesk").tense(Tense::Present));
        let indirect = Clause::new()
            .subject(Pronoun::they())
            .verb(Verb::new("tesk").tense(Tense::Present));

        let direct = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .quote(complement(direct))
            .verb(Verb::new("plom").tense(Tense::Present))
            .render()
            .expect("a clause");
        let indirect = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .quote(complement(indirect))
            .verb(Verb::new("plom").tense(Tense::Present))
            .render()
            .expect("a clause");

        assert_eq!(direct, "Woltku i va i teskem ko plomem.");
        assert_eq!(indirect, "Woltku i ve i teskem ko plomem.");
    }

    #[test]
    fn reported_tense_does_not_shift() {
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .quote(complement(
                Clause::new()
                    .subject(Pronoun::they())
                    .verb(Verb::new("tesk").tense(Tense::Future)),
            ))
            .verb(Verb::new("plom").tense(Tense::Past))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku i ve i teskun ko plomek.");
    }

    #[test]
    fn a_complement_can_sit_inside_a_relative() {
        let relative = Relative::new(Sentence::new(
            Clause::new()
                .subject(Noun::name("wolt", "ku"))
                .quote(complement(
                    Clause::new()
                        .subject(Noun::new("golt", "ku"))
                        .verb(Verb::new("brek").tense(Tense::Past)),
                ))
                .verb(Verb::new("plom").tense(Tense::Past)),
        ))
        .expect("a relative");
        let sentence = Clause::new()
            .subject(Noun::new("gub", "na").relative(relative))
            .verb(Verb::new("plen").tense(Tense::Past))
            .render()
            .expect("a clause");
        assert_eq!(
            sentence,
            "Woltku i goltku i brekek ko plomek ʃ gubna i plenek."
        );
    }

    #[test]
    fn a_relative_can_sit_inside_a_complement() {
        let relative = Relative::new(Sentence::new(
            Clause::new()
                .object(Noun::new("golt", "ku").case(Case::Accusative))
                .verb(Verb::new("brek").tense(Tense::Past)),
        ))
        .expect("a relative");
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .quote(complement(
                Clause::new()
                    .subject(Noun::new("gub", "na").relative(relative))
                    .verb(Verb::new("plen").tense(Tense::Past)),
            ))
            .verb(Verb::new("plom").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(
            sentence,
            "Woltku i goltku u brekek ʃ gubna i plenek ko plomem."
        );
    }

    #[test]
    fn a_complement_ends_in_ko() {
        let complement = complement(Clause::new().verb(Verb::new("plen").tense(Tense::Past)));
        assert_eq!(
            complement
                .words()
                .expect("words")
                .last()
                .map(String::as_str),
            Some("ko")
        );
    }

    #[test]
    fn a_complement_allows_an_address_and_a_question() {
        let addressed = Sentence::new(
            Clause::new()
                .address(Noun::name("wolt", "ku"))
                .verb(Verb::new("plen").tense(Tense::Past)),
        );
        let asked = Sentence::new(
            Clause::new()
                .verb(Verb::new("plen").tense(Tense::Past))
                .question(),
        );
        assert!(Quote::new(addressed).is_ok());
        assert!(Quote::new(asked).is_ok());
    }

    #[test]
    fn an_empty_complement_is_incomplete() {
        assert_eq!(
            Quote::new(Sentence::default()),
            Err(PhraseError::QuoteIncomplete)
        );
        let subject_only = Clause::new().subject(Noun::new("gub", "na"));
        assert_eq!(
            Quote::new(Sentence::new(subject_only)),
            Err(PhraseError::QuoteIncomplete)
        );
    }

    #[test]
    fn a_complement_conflicts_with_an_object_or_predicate() {
        let quote = complement(
            Clause::new()
                .subject(Noun::new("golt", "ku"))
                .verb(Verb::new("brek").tense(Tense::Past)),
        );
        let with_object = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .quote(quote.clone())
            .object(Noun::new("mok", "na").case(Case::Accusative))
            .verb(Verb::new("plom").tense(Tense::Present));
        let with_predicate = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .quote(quote)
            .predicate(Noun::new("gub", "na"))
            .verb(Verb::new("plom").tense(Tense::Present));

        assert_eq!(with_object.render(), Err(PhraseError::QuoteConflict));
        assert_eq!(with_predicate.render(), Err(PhraseError::QuoteConflict));
    }

    #[test]
    fn a_complement_needs_a_matrix_verb() {
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .quote(complement(
                Clause::new()
                    .subject(Noun::new("golt", "ku"))
                    .verb(Verb::new("brek").tense(Tense::Past)),
            ));
        assert_eq!(sentence.render(), Err(PhraseError::QuoteWithoutVerb));
    }

    fn modal(mood: Mood) -> String {
        Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .object(Noun::new("golt", "ku").case(Case::Accusative))
            .mood(mood)
            .verb(Verb::new("brek").tense(Tense::Present))
            .render()
            .expect("a clause")
    }

    fn modal_negated(mood: Mood) -> String {
        Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .object(Noun::new("golt", "ku").case(Case::Accusative))
            .mood(mood)
            .negated()
            .verb(Verb::new("brek").tense(Tense::Present))
            .render()
            .expect("a clause")
    }

    #[test]
    fn the_modal_values_render() {
        assert_eq!(modal(Mood::Can), "Woltku i goltku u ki brekem.");
        assert_eq!(modal(Mood::Cannot), "Woltku i goltku u nu ki brekem.");
        assert_eq!(modal(Mood::May), "Woltku i goltku u pi brekem.");
        assert_eq!(modal(Mood::MayNot), "Woltku i goltku u nu pi brekem.");
        assert_eq!(modal(Mood::Must), "Woltku i goltku u si brekem.");
        assert_eq!(modal(Mood::NeedNot), "Woltku i goltku u nu si brekem.");
    }

    #[test]
    fn a_negated_verb_follows_the_modal() {
        assert_eq!(modal_negated(Mood::Can), "Woltku i goltku u ki nu brekem.");
        assert_eq!(modal_negated(Mood::May), "Woltku i goltku u pi nu brekem.");
        assert_eq!(modal_negated(Mood::Must), "Woltku i goltku u si nu brekem.");
    }

    #[test]
    fn a_double_negative_is_marked_but_grammatical() {
        assert_eq!(
            modal_negated(Mood::Cannot),
            "Woltku i goltku u nu ki nu brekem."
        );
    }

    #[test]
    fn the_hedge_is_outermost() {
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .object(Noun::new("golt", "ku").case(Case::Accusative))
            .hedged()
            .mood(Mood::Cannot)
            .verb(Verb::new("brek").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku i goltku u pe nu ki brekem.");
    }

    #[test]
    fn the_hedge_sits_outside_a_negated_modal() {
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .object(Noun::new("golt", "ku").case(Case::Accusative))
            .hedged()
            .mood(Mood::Must)
            .negated()
            .verb(Verb::new("brek").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku i goltku u pe si nu brekem.");
    }

    #[test]
    fn a_mood_precedes_a_predicate_noun() {
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .mood(Mood::Must)
            .predicate(Noun::new("gub", "na"))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku i si gubna.");
    }

    #[test]
    fn a_mood_makes_a_bare_verb_finite() {
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .mood(Mood::Can)
            .verb(Verb::new("brek"))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku i ki brek.");
    }

    #[test]
    fn an_imperative_is_a_bare_verb() {
        let clause = Clause::new().verb(Verb::new("brek"));
        assert_eq!(clause.render().expect("a clause"), "Brek.");
        let negative = Clause::new().verb(Verb::new("brek")).negated();
        assert_eq!(negative.render().expect("a clause"), "Nu brek.");
    }

    #[test]
    fn a_complement_carries_its_own_mood() {
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .quote(complement(
                Clause::new()
                    .subject(Noun::new("gub", "na"))
                    .object(Noun::new("golt", "ku").case(Case::Accusative))
                    .mood(Mood::Cannot)
                    .verb(Verb::new("brek").tense(Tense::Past)),
            ))
            .verb(Verb::new("plom").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(
            sentence,
            "Woltku i gubna i goltku u nu ki brekek ko plomem."
        );
    }

    #[test]
    fn a_relative_carries_its_own_mood() {
        let relative = Relative::new(Sentence::new(
            Clause::new()
                .object(Noun::new("golt", "ku").case(Case::Accusative))
                .mood(Mood::Must)
                .negated()
                .verb(Verb::new("brek").tense(Tense::Past)),
        ))
        .expect("a relative");
        let sentence = Clause::new()
            .subject(Noun::new("gub", "na").relative(relative))
            .verb(Verb::new("plen").tense(Tense::Past))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Goltku u si nu brekek ʃ gubna i plenek.");
    }

    #[test]
    fn a_hedge_can_scope_inside_a_complement() {
        let inside = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .quote(complement(
                Clause::new()
                    .subject(Noun::new("golt", "ku"))
                    .hedged()
                    .verb(Verb::new("brek").tense(Tense::Past)),
            ))
            .verb(Verb::new("plom").tense(Tense::Present))
            .render()
            .expect("a clause");
        let outside = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .quote(complement(
                Clause::new()
                    .subject(Noun::new("golt", "ku"))
                    .verb(Verb::new("brek").tense(Tense::Past)),
            ))
            .hedged()
            .verb(Verb::new("plom").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(inside, "Woltku i goltku i pe brekek ko plomem.");
        assert_eq!(outside, "Woltku i goltku i brekek ko pe plomem.");
    }

    #[test]
    fn a_mood_sits_before_the_question_particle() {
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .object(Noun::new("golt", "ku").case(Case::Accusative))
            .mood(Mood::Can)
            .verb(Verb::new("brek").tense(Tense::Present))
            .question()
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku i goltku u ki brekem ke.");
    }

    #[test]
    fn a_hedge_allows_a_predicate_clause() {
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .hedged()
            .predicate(Noun::new("gub", "na"))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Woltku i pe gubna.");
    }

    #[test]
    fn a_mood_needs_a_predicate() {
        let clause = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .mood(Mood::Must);
        assert_eq!(clause.render(), Err(PhraseError::OperatorWithoutPredicate));
    }

    #[test]
    fn a_hedge_needs_a_finite_clause() {
        let clause = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .hedged()
            .verb(Verb::new("brek"));
        assert_eq!(clause.render(), Err(PhraseError::HedgeOnImperative));
    }

    fn condition(clause: Clause) -> Condition {
        Condition::new(Sentence::new(clause)).expect("a condition")
    }

    #[test]
    fn a_condition_precedes_its_apodosis() {
        let sentence = Sentence::new(
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .verb(Verb::new("plen").tense(Tense::Past)),
        )
        .condition(condition(
            Clause::new()
                .subject(Noun::new("golt", "ku"))
                .verb(Verb::new("brek").tense(Tense::Past)),
        ))
        .render()
        .expect("a sentence");
        assert_eq!(sentence, "Goltku i brekek se gubna i plenek.");
    }

    #[test]
    fn a_condition_keeps_its_own_tense() {
        let sentence = Sentence::new(
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .verb(Verb::new("plen").tense(Tense::Future)),
        )
        .condition(condition(
            Clause::new()
                .subject(Noun::new("golt", "ku"))
                .verb(Verb::new("brek").tense(Tense::Present)),
        ))
        .render()
        .expect("a sentence");
        assert_eq!(sentence, "Goltku i brekem se gubna i plenun.");
    }

    #[test]
    fn a_negated_protasis_keeps_nu_inside() {
        let sentence = Sentence::new(
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .verb(Verb::new("plen").tense(Tense::Past)),
        )
        .condition(condition(
            Clause::new()
                .subject(Noun::new("golt", "ku"))
                .negated()
                .verb(Verb::new("brek").tense(Tense::Past)),
        ))
        .render()
        .expect("a sentence");
        assert_eq!(sentence, "Goltku i nu brekek se gubna i plenek.");
    }

    #[test]
    fn a_mood_in_the_apodosis_follows_se() {
        let sentence = Sentence::new(
            Clause::new()
                .mood(Mood::Must)
                .verb(Verb::new("plen").tense(Tense::Present)),
        )
        .condition(condition(
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .object(Noun::new("golt", "ku").case(Case::Accusative))
                .verb(Verb::new("brek").tense(Tense::Past)),
        ))
        .render()
        .expect("a sentence");
        assert_eq!(sentence, "Gubna i goltku u brekek se si plenem.");
    }

    #[test]
    fn a_question_belongs_to_the_apodosis() {
        let sentence = Sentence::new(
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .verb(Verb::new("plen").tense(Tense::Present))
                .question(),
        )
        .condition(condition(
            Clause::new()
                .subject(Noun::new("golt", "ku"))
                .verb(Verb::new("brek").tense(Tense::Past)),
        ))
        .render()
        .expect("a sentence");
        assert_eq!(sentence, "Goltku i brekek se gubna i plenem ke.");
    }

    #[test]
    fn a_coordinated_protasis_closes_once() {
        let protasis = Sentence::new(
            Clause::new()
                .subject(Noun::new("golt", "ku"))
                .verb(Verb::new("brek").tense(Tense::Past)),
        )
        .and(
            Clause::new()
                .subject(Noun::new("vult", "ku"))
                .verb(Verb::new("brek").tense(Tense::Past)),
        );
        let sentence = Sentence::new(
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .verb(Verb::new("plen").tense(Tense::Past)),
        )
        .condition(Condition::new(protasis).expect("a condition"))
        .render()
        .expect("a sentence");
        assert_eq!(
            sentence,
            "Goltku i brekek ka vultku i brekek se gubna i plenek."
        );
    }

    #[test]
    fn a_coordinated_apodosis_closes_after_se() {
        let sentence = Sentence::new(
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .verb(Verb::new("plen").tense(Tense::Past)),
        )
        .and(
            Clause::new()
                .subject(Noun::new("vult", "ku"))
                .verb(Verb::new("brek").tense(Tense::Past)),
        )
        .condition(condition(
            Clause::new()
                .subject(Noun::new("golt", "ku"))
                .verb(Verb::new("brek").tense(Tense::Past)),
        ))
        .render()
        .expect("a sentence");
        assert_eq!(
            sentence,
            "Goltku i brekek se gubna i plenek ka vultku i brekek."
        );
    }

    #[test]
    fn a_condition_nests_to_the_right() {
        let inner = Sentence::new(
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .verb(Verb::new("plen").tense(Tense::Past)),
        )
        .condition(condition(
            Clause::new()
                .subject(Noun::new("vult", "ku"))
                .verb(Verb::new("brek").tense(Tense::Past)),
        ));
        let sentence = inner
            .condition(condition(
                Clause::new()
                    .subject(Noun::new("golt", "ku"))
                    .verb(Verb::new("brek").tense(Tense::Past)),
            ))
            .render()
            .expect("a sentence");
        assert_eq!(
            sentence,
            "Goltku i brekek se vultku i brekek se gubna i plenek."
        );
    }

    #[test]
    fn a_condition_can_sit_inside_a_complement() {
        let conditional = Sentence::new(
            Clause::new()
                .subject(Noun::new("gub", "na"))
                .verb(Verb::new("plen").tense(Tense::Past)),
        )
        .condition(condition(
            Clause::new()
                .subject(Noun::new("golt", "ku"))
                .verb(Verb::new("brek").tense(Tense::Past)),
        ));
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .quote(Quote::new(conditional).expect("a complement"))
            .verb(Verb::new("plom").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(
            sentence,
            "Woltku i goltku i brekek se gubna i plenek ko plomem."
        );
    }

    #[test]
    fn a_condition_can_sit_inside_a_relative() {
        let relative = Relative::new(
            Sentence::new(Clause::new().verb(Verb::new("plen").tense(Tense::Past))).condition(
                condition(
                    Clause::new()
                        .subject(Noun::new("golt", "ku"))
                        .verb(Verb::new("brek").tense(Tense::Past)),
                ),
            ),
        )
        .expect("a relative");
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .object(
                Noun::new("gub", "na")
                    .relative(relative)
                    .case(Case::Accusative),
            )
            .verb(Verb::new("glot").tense(Tense::Present).sentient_object())
            .render()
            .expect("a clause");
        assert_eq!(
            sentence,
            "Woltku i goltku i brekek se plenek ʃ gubna u glotemin."
        );
    }

    #[test]
    fn a_low_condition_renders() {
        let sentence = Sentence::new(
            Clause::new()
                .subject(Noun::low("gub"))
                .verb(Verb::new("plen").tense(Tense::Past)),
        )
        .condition(condition(
            Clause::new()
                .subject(Noun::low("golt"))
                .verb(Verb::new("brek").tense(Tense::Past)),
        ))
        .render()
        .expect("a sentence");
        assert_eq!(sentence, "Golt i brekek se gub i plenek.");
    }

    #[test]
    fn a_condition_ends_in_se() {
        let condition = condition(Clause::new().verb(Verb::new("plen").tense(Tense::Past)));
        assert_eq!(
            condition.words().expect("words").last().map(String::as_str),
            Some("se")
        );
    }

    #[test]
    fn a_condition_allows_an_address() {
        let sentence = Sentence::new(
            Clause::new()
                .address(Noun::name("wolt", "ku"))
                .subject(Noun::new("golt", "ku"))
                .verb(Verb::new("brek").tense(Tense::Past)),
        );
        assert!(Condition::new(sentence).is_ok());
    }

    #[test]
    fn a_condition_needs_a_predicate() {
        let sentence = Sentence::new(Clause::new().subject(Noun::new("golt", "ku")));
        assert_eq!(
            Condition::new(sentence),
            Err(PhraseError::ConditionIncomplete)
        );
    }

    #[test]
    fn a_condition_may_not_ask_a_question() {
        let sentence = Sentence::new(
            Clause::new()
                .subject(Noun::new("golt", "ku"))
                .verb(Verb::new("brek").tense(Tense::Past))
                .question(),
        );
        assert_eq!(
            Condition::new(sentence),
            Err(PhraseError::ConditionNotDeclarative)
        );
    }

    #[test]
    fn an_empty_condition_is_incomplete() {
        assert_eq!(
            Condition::new(Sentence::default()),
            Err(PhraseError::ConditionIncomplete)
        );
    }

    #[test]
    fn a_lore_root_renders_in_a_clause() {
        let lexicon = Lexicon::embedded();
        let mission = lexicon
            .lore_roots
            .iter()
            .find(|root| root.gloss == "mission")
            .expect("mission");
        let sentence = Clause::new()
            .subject(Noun::name("wolt", "ku"))
            .object(Noun::new(&mission.id, "na").case(Case::Accusative))
            .verb(Verb::new("huld").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert!(sentence.contains(&mission.id), "{sentence}");
        assert!(sentence.ends_with(" u huldem."), "{sentence}");
    }

    #[test]
    fn a_crypto_lore_word_renders_in_a_clause() {
        let sentence = Clause::new()
            .subject(Noun::new("gub", "na"))
            .object(Noun::low("bags").case(Case::Accusative))
            .verb(Verb::new("kapt").tense(Tense::Past))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Gubna i bags u kaptek.");

        let sentence = Clause::new()
            .subject(Noun::new("gub", "na"))
            .verb(Verb::new("jeet").tense(Tense::Present))
            .render()
            .expect("a clause");
        assert_eq!(sentence, "Gubna i jeetem.");
    }
}
