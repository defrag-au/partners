//! The Perpish lexicon: roots, affixes and name frames.
//!
//! Data lives in `data/*.psv` (pipe-separated values), the same shape as
//! `muglish`'s lexicon. Code owns the types and validation; adding vocabulary
//! is a data edit.

use std::collections::HashSet;
use std::fmt;
use std::sync::LazyLock;

use crate::phonology::{CODAS, ONSET_CLUSTERS, VOWELS, is_legal_romanization};
use crate::rng::{Rng, fnv1a};
use crate::{morphology, validate};

pub const ROOTS_PSV: &str = include_str!("../data/roots.psv");
pub const AFFIXES_PSV: &str = include_str!("../data/affixes.psv");
pub const FRAMES_PSV: &str = include_str!("../data/frames.psv");
pub const NAME_ROOTS_PSV: &str = include_str!("../data/name_roots.psv");
/// Phrase-layer concepts. Their roots are generated deterministically and are
/// never part of the naming pool.
pub const CONCEPTS_PSV: &str = include_str!("../data/concepts.psv");
/// A second concept batch, loaded after the first. Glosses already present in
/// an earlier batch or in `roots.psv` are skipped.
pub const CONCEPTS2_PSV: &str = include_str!("../data/concepts2.psv");
/// Fixed lore words for deliberate cognates and crypto-native vocabulary.
/// Never generated, and never part of the naming pool.
pub const LORE_WORDS_PSV: &str = include_str!("../data/lore_words.psv");

/// Which layer of the language a word belongs to. Only `Common` enters a base
/// PERPS token name; the faction registers are reserved for Ascension.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Register {
    Common,
    High,
    Loan,
    /// Phrase-layer vocabulary. Never enters a generated name.
    Lore,
    Genovault,
    Kraashers,
    AstroSchism,
    Reserved,
}

impl Register {
    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "common" => Self::Common,
            "high" => Self::High,
            "loan" => Self::Loan,
            "lore" => Self::Lore,
            "genovault" => Self::Genovault,
            "kraashers" => Self::Kraashers,
            "astroschism" => Self::AstroSchism,
            "reserved" => Self::Reserved,
            _ => return None,
        })
    }
}

/// A root's semantic class, for the future phrase layer and for class-aware
/// name frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RootClass {
    Body,
    Lab,
    Coin,
    Defect,
    Quality,
    Action,
    Place,
    Faction,
    Tool,
    Object,
    Food,
    Animal,
    Reserved,
}

impl RootClass {
    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "body" => Self::Body,
            "lab" => Self::Lab,
            "coin" => Self::Coin,
            "defect" => Self::Defect,
            "quality" => Self::Quality,
            "action" => Self::Action,
            "place" => Self::Place,
            "faction" => Self::Faction,
            "tool" => Self::Tool,
            "object" => Self::Object,
            "food" => Self::Food,
            "animal" => Self::Animal,
            "reserved" => Self::Reserved,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug)]
pub struct Root {
    pub id: String,
    pub gloss: String,
    pub class: RootClass,
    pub register: Register,
    pub roles: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AffixKind {
    Suffix,
    NameSuffix,
}

impl AffixKind {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "suffix" => Some(Self::Suffix),
            "name_suffix" => Some(Self::NameSuffix),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Affix {
    pub id: String,
    pub gloss: String,
    pub kind: AffixKind,
    pub register: Register,
    pub roles: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Root,
    Body,
    Gear,
    Food,
    Animal,
    Loan,
    Dim,
    Agent,
    Pej,
}

impl Slot {
    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "root" => Self::Root,
            "body" => Self::Body,
            "gear" => Self::Gear,
            "food" => Self::Food,
            "animal" => Self::Animal,
            "loan" => Self::Loan,
            "dim" => Self::Dim,
            "agent" => Self::Agent,
            "pej" => Self::Pej,
            _ => return None,
        })
    }
}

/// Whether `root` can fill a frame slot. Root slots draw from the common
/// register; class slots draw from anything not reserved; a loan slot draws
/// only from the loan register.
pub fn root_matches(slot: Slot, root: &Root) -> bool {
    match slot {
        Slot::Root => {
            root.register == Register::Common && root.roles.iter().any(|role| role == "root")
        }
        Slot::Body => root.register != Register::Reserved && root.class == RootClass::Body,
        Slot::Gear => {
            root.register != Register::Reserved
                && matches!(root.class, RootClass::Tool | RootClass::Object)
        }
        Slot::Food => root.register != Register::Reserved && root.class == RootClass::Food,
        Slot::Animal => root.register != Register::Reserved && root.class == RootClass::Animal,
        Slot::Loan => root.register == Register::Loan,
        Slot::Dim | Slot::Agent | Slot::Pej => false,
    }
}

#[derive(Clone, Debug)]
pub struct Frame {
    pub id: String,
    pub slots: Vec<Slot>,
    pub weight: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LexError {
    pub source: &'static str,
    pub line: usize,
    pub message: String,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let source = self.source;
        let line = self.line;
        let message = &self.message;
        write!(f, "{source}:{line}: {message}")
    }
}

impl std::error::Error for LexError {}

fn error(source: &'static str, line: usize, message: impl Into<String>) -> LexError {
    LexError {
        source,
        line,
        message: message.into(),
    }
}

fn data_rows<'a>(
    source: &'static str,
    src: &'a str,
    columns: usize,
) -> Result<Vec<(usize, Vec<&'a str>)>, LexError> {
    let mut rows = Vec::new();
    let mut header_seen = false;
    for (index, line) in src.lines().enumerate() {
        let line_no = index + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let cells: Vec<&str> = trimmed.split('|').map(str::trim).collect();
        if !header_seen {
            header_seen = true;
            if cells.len() != columns {
                let actual = cells.len();
                return Err(error(
                    source,
                    line_no,
                    format!("header has {actual} columns, expected {columns}"),
                ));
            }
            continue;
        }
        if cells.len() != columns {
            let actual = cells.len();
            return Err(error(
                source,
                line_no,
                format!("row has {actual} columns, expected {columns}"),
            ));
        }
        rows.push((line_no, cells));
    }
    if !header_seen {
        return Err(error(source, 1, "missing header"));
    }
    if rows.is_empty() {
        return Err(error(source, 1, "no data rows"));
    }
    Ok(rows)
}

fn parse_roles(cell: &str) -> Vec<String> {
    cell.split(',')
        .map(str::trim)
        .filter(|role| !role.is_empty())
        .map(str::to_string)
        .collect()
}

pub fn load_roots(src: &str) -> Result<Vec<Root>, LexError> {
    let rows = data_rows("roots.psv", src, 5)?;
    let mut roots = Vec::with_capacity(rows.len());
    let mut ids = HashSet::new();
    for (line, cells) in rows {
        let id = cells[0].to_string();
        if !ids.insert(id.clone()) {
            return Err(error(
                "roots.psv",
                line,
                format!("duplicate root id `{id}`"),
            ));
        }
        if id.len() < 2 || id.len() > 10 || !is_legal_romanization(&id) {
            return Err(error(
                "roots.psv",
                line,
                format!("root id `{id}` is not legal Perpish"),
            ));
        }
        if cells[1].is_empty() {
            return Err(error(
                "roots.psv",
                line,
                format!("root `{id}` has no gloss"),
            ));
        }
        let class_cell = cells[2];
        let class = RootClass::parse(class_cell).ok_or_else(|| {
            error(
                "roots.psv",
                line,
                format!("root `{id}` has unknown class `{class_cell}`"),
            )
        })?;
        let register_cell = cells[3];
        let register = Register::parse(register_cell).ok_or_else(|| {
            error(
                "roots.psv",
                line,
                format!("root `{id}` has unknown register `{register_cell}`"),
            )
        })?;
        let roles = parse_roles(cells[4]);
        if roles.is_empty() {
            return Err(error(
                "roots.psv",
                line,
                format!("root `{id}` has no roles"),
            ));
        }
        roots.push(Root {
            id,
            gloss: cells[1].to_string(),
            class,
            register,
            roles,
        });
    }
    Ok(roots)
}

pub fn load_affixes(src: &str) -> Result<Vec<Affix>, LexError> {
    let rows = data_rows("affixes.psv", src, 5)?;
    let mut affixes = Vec::with_capacity(rows.len());
    let mut ids = HashSet::new();
    for (line, cells) in rows {
        let id = cells[0].to_string();
        if !ids.insert(id.clone()) {
            return Err(error(
                "affixes.psv",
                line,
                format!("duplicate affix id `{id}`"),
            ));
        }
        if id.is_empty() || id.len() > 5 || !is_legal_romanization(&id) {
            return Err(error(
                "affixes.psv",
                line,
                format!("affix id `{id}` is not legal Perpish"),
            ));
        }
        if cells[1].is_empty() {
            return Err(error(
                "affixes.psv",
                line,
                format!("affix `{id}` has no gloss"),
            ));
        }
        let kind_cell = cells[2];
        let kind = AffixKind::parse(kind_cell).ok_or_else(|| {
            error(
                "affixes.psv",
                line,
                format!("affix `{id}` has unknown kind `{kind_cell}`"),
            )
        })?;
        let register_cell = cells[3];
        let register = Register::parse(register_cell).ok_or_else(|| {
            error(
                "affixes.psv",
                line,
                format!("affix `{id}` has unknown register `{register_cell}`"),
            )
        })?;
        let roles = parse_roles(cells[4]);
        if roles.is_empty() {
            return Err(error(
                "affixes.psv",
                line,
                format!("affix `{id}` has no roles"),
            ));
        }
        affixes.push(Affix {
            id,
            gloss: cells[1].to_string(),
            kind,
            register,
            roles,
        });
    }
    Ok(affixes)
}

/// Forms that are grammar, numerals or canon, so they can never be names.
const RESERVED_NAME_FORMS: &[&str] = &[
    "nu", "ka", "to", "po", "ke", "va", "vu", "ve", "vo", "i", "u", "a", "e", "o", "ha", "wo",
    "pa", "fe", "shu", "ya", "cho", "gub", "pik", "tav", "skop", "mek", "sun", "krip", "dol",
    "vash", "zom", "dun", "sarn", "vot", "vap", "gen", "kraas", "ast",
];

/// Load the name-only roots: pronounceable stems with no gloss and no class.
///
/// A name root may not be a word. The check is against every root id and every
/// root-plus-affix form, so a stem can never shadow a noun, a verb or a
/// generated name, and it can never claim a function word, a numeral or a
/// reserved canon name.
pub fn load_name_roots(
    src: &str,
    roots: &[Root],
    affixes: &[Affix],
) -> Result<Vec<String>, LexError> {
    let rows = data_rows("name_roots.psv", src, 1)?;
    let mut stems = Vec::with_capacity(rows.len());
    let mut ids = HashSet::new();
    for (line, cells) in rows {
        let id = cells[0].to_string();
        if !ids.insert(id.clone()) {
            return Err(error(
                "name_roots.psv",
                line,
                format!("duplicate name root `{id}`"),
            ));
        }
        if !is_legal_romanization(&id) || !validate::is_valid(&morphology::capitalize(&id)) {
            return Err(error(
                "name_roots.psv",
                line,
                format!("name root `{id}` is not a legal name"),
            ));
        }
        if RESERVED_NAME_FORMS.contains(&id.as_str()) {
            return Err(error(
                "name_roots.psv",
                line,
                format!("name root `{id}` is reserved"),
            ));
        }
        if roots.iter().any(|root| root.id == id)
            || roots.iter().any(|root| {
                affixes
                    .iter()
                    .any(|affix| morphology::suffix_str(&root.id, affix) == id)
            })
        {
            return Err(error(
                "name_roots.psv",
                line,
                format!("name root `{id}` is already a word"),
            ));
        }
        stems.push(id);
    }
    Ok(stems)
}

#[derive(Clone, Debug)]
struct Concept {
    gloss: String,
    class: RootClass,
}

fn load_concepts(src: &str, source: &'static str) -> Result<Vec<Concept>, LexError> {
    let mut concepts = Vec::new();
    for (index, line) in src.lines().enumerate() {
        let line_no = index + 1;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        if cells[0] == "gloss" {
            continue;
        }
        if cells.len() != 2 {
            return Err(error(
                source,
                line_no,
                format!("expected 2 cells, found {}", cells.len()),
            ));
        }
        let gloss = cells[0];
        if gloss.is_empty() {
            return Err(error(source, line_no, "concept has no gloss"));
        }
        let class = RootClass::parse(cells[1]).ok_or_else(|| {
            error(
                source,
                line_no,
                format!("concept `{gloss}` has unknown class `{}`", cells[1]),
            )
        })?;
        concepts.push(Concept {
            gloss: gloss.to_string(),
            class,
        });
    }
    Ok(concepts)
}

/// A small safety net for the generated roots. The regular gate catches illegal
/// forms; this catches the handful of English words and slurs that would be
/// obvious in a dictionary.
const BLOCKED_ROOT_SUBSTRINGS: &[&str] = &[
    "fuk", "fuc", "shit", "cunt", "dick", "cock", "tits", "bitch", "slut", "whore", "rape", "nazi",
    "kys", "nig", "fag", "sex", "cum", "piss", "anus", "anal", "boob", "dildo", "penis", "vagina",
];

/// Exact forms that read as English or as the high-fantasy register the root
/// file explicitly avoids. The generated roots are random; this is the taste
/// gate that keeps them from reading as words a reader already knows.
const BLOCKED_ROOTS: &str = concat!(
    "bad bag ban bar bat bed beg bet bid big bin bit bog box boy bug bun bus but buy ",
    "cab can cap car cat cob cod cog cop cot cow cry cub cup cut dab dad dam den dew did ",
    "dig dim dip dog dot dry dub dug dye ear eat egg eel elf elk elm end eye fad fan far ",
    "fat fed fee few fig fin fir fit fix fly fog for fox fry fun fur gag gap gas gel gem ",
    "get gum gun gut guy gym had ham hat hay hem hen her hid him hip his hit hog hop hot ",
    "how hub hug hum hut ice ill ink inn ion ire its ivy jab jam jar jaw jay jet jig job ",
    "jog jot joy jug jut keg key kid kin kit lab lad lag lap law lay led leg let lid lie ",
    "lip lit log lot low lug mad man map mar mat maw men met mob mop mow mud mug nab nag ",
    "nap net new nib nil nip nod nor not now nun nut oak oar oat odd off oil old one opt ",
    "orb ore our out owe owl own pad pal pan par pat paw pay pea peg pen pep per pet pew ",
    "pie pig pin pit ply pod pop pot pro pry pub pug pun pup put rag ram ran rap rat raw ",
    "ray red rib rid rig rim rip rob rod rot row rub rug rum run rut sad sag sap sat saw ",
    "say sea see set sew she shy sin sip sir sit six ski sky sly sob sod son sop sow soy ",
    "spa spy sty sub sue sum sun tab tad tag tan tap tar tax tea ten the thy tie tin tip ",
    "toe ton too top tot tow toy try tub tug two urn use van vat vet via vie vow wag war ",
    "was wax way web wed wee wet who why wig win wit woe wok won woo wow wry yak yam yap ",
    "yaw yes yet yew you zap zip zoo ",
    "bep blet blib deb der dop dos drab dreg dug fem fup geg gig got hed hom jop ket kor ",
    "kous laip lod meb mig mis mos nan nib nob pam pek ping plak pol prum shab shed shin ",
    "skat slag slang slol snil snim spir spum teb til tog tor ",
    "krag skab vrek krug zog grog grit morg nazg saur ork uruk troll ogre goblin dwarf rune ",
    "wyrm wyrd ",
    // Second pass: forms the system dictionary caught after the first filter.
    "spar strub kreis mout slour splat spaik snot kreng raul train plus bon glis glop skeg ",
    "sken bred grab drat sprat klip spun sig drub strum stag glar dun stob krait spug mem ",
    "glen gaun dreng saim shot bled grum plang drib snod hup blip pled stib maud slit mas ",
    "strom yep youp waik blat slur lan rong brut chen snub trag slim yas yed rad stop prat ",
    "skag grin flip spret lung bam drug glaur brat wid snug stug flob young blup shun stim ",
    "sid skep glut plud sprag prep string plan trod prig kris jin splet flung dram gil ged ",
    "gros jim fail blot trek chug tram gul stun snur les sprug snob slum drouk chip brad ",
    "bob flan snail flour bong noun chin wat slob sail sneb yis prong skil snab brab dom ",
    "pram sting sker flop grat fob fug plap split bos sham jed chil drum plot bur blad trig ",
    "hag drung snop sled wun kras bing hon mir seit song ",
    // Third pass.
    "sur droud trim staun nar fid jat tong bab trun rein snog prog spin plout glug streng ",
    "bas mum dag dal slam wap beid stroup pir pus traik stid sned blan sud brig fet sput ",
    "chum snag daub zan snum vang tig trug pleb stain nais ",
    // Fourth pass.
    "lop kraut tron klop gram skin glair strong stair sang reg sar bret vod das skim sher sprod",
    // Fifth pass: the second concept batch. Deliberate cognates and loans live
    // in `lore_words.psv`; every form here was a false friend, so it re-rolls.
    "grim boun rung skip lek bom stauk slip step strip snup strain ret tum grein taur ",
    "yon blab stem spang stan char spreng glad steg ked sprung skit fud stut yom strait ",
    "nous kang val rail deg dak prut stog drop skid zad tib plup sog meng prod ",
    "slap san drag bis blur greg skout drip sam lout stub wir strut chaus bring ker ",
    "flong wud strang strap snib stot kob spud han mot ron seg wob strag grad glib ",
    "ser flak mung prad yang sped mib mim slot gris yin spaid grip slat lat foun ",
    "trin grus spad bud dup grun star sleb tran dung dob stum shop spot nim slop ",
    "ras slab chab strid flub wop ting spong stoup stram bleb slud blas yat nul glam ",
    "slid flet gan non wem mong bail trub chut sab las mer roud raun being dud ",
    "sen nat stab lis fled yun brail rus chal stang zar slug slad dis chad strit ",
    "brit spit jun stir maul sprad spam gip stod plim steid shod keid din vim kip ",
    "mag strung jap grid yer rok pon ler bran stong sprain trout slung plum snout bap ",
    "steng sling sprang gib mes strop shel slod trip glum vog glor teng mal nep gus ",
    "skun vip mod stung bib stour blub reb dod fen snap zak trog sprong shul rais ",
    "braid plod stap rain slain trap hob naik ling prob skair pob gleg bes sup pong ",
    "grub brag gon spat chet plug klaus tim tom trait spur sim tun flag kon staid ",
    "ship yok brob zer brain wis fon pais stet tam hong gud wur gaub zig lim ",
    "group plain glom keb shik jing flail kol wes kral rab bum jon grout hak prim ",
    "pip kling fair mein kaid gid chain len jong beng dan skel ",
    // Sixth pass: forms exposed by the fifth pass's re-rolls.
    "sprod grim mab kung jaun fang mor wang dar skein spig ming shor staup tret shog ",
    "grig tout zag ning pul gang tat kil soup laud snip stout glaum wog gat sprout ",
    "ring kran pud hep drail bais shat pim moup nak trot bang wen slaum ted kat ",
    "del slog fling slait ben ger sus dit tod yus dum sprig flog neil spout straik ",
    "sten spak hing ching zing plat stud god chub drang yad shag wan zen blout dib ",
    "huk ",
    // Seventh pass.
    "hod lam dais stoun flat tup gor kim stret mon lin ken vas grain ging gab zed ",
    "vug cham dol waur paut gait pom ",
    // Eighth pass.
    "wim mog cheng "
);

fn generate_lore_roots(
    concepts: &[Concept],
    roots: &[Root],
    affixes: &[Affix],
    name_roots: &[String],
    reserved: &[Root],
) -> Vec<Root> {
    let mut used: HashSet<String> = roots.iter().map(|root| root.id.clone()).collect();
    used.extend(affixes.iter().map(|affix| affix.id.clone()));
    used.extend(name_roots.iter().cloned());
    used.extend(reserved.iter().map(|word| word.id.clone()));
    let mut glosses: HashSet<String> = roots
        .iter()
        .map(|root| root.gloss.to_ascii_lowercase())
        .collect();
    glosses.extend(reserved.iter().map(|word| word.gloss.to_ascii_lowercase()));
    let mut lore = Vec::new();
    for concept in concepts {
        let gloss = concept.gloss.to_ascii_lowercase();
        if !glosses.insert(gloss) {
            continue;
        }
        let mut salt = 0_u64;
        loop {
            let candidate = invent_root(&concept.gloss, salt);
            if !used.contains(&candidate)
                && !BLOCKED_ROOTS
                    .split_whitespace()
                    .any(|word| word == candidate)
                && !BLOCKED_ROOT_SUBSTRINGS
                    .iter()
                    .any(|banned| candidate.contains(banned))
                && is_legal_romanization(&candidate)
            {
                used.insert(candidate.clone());
                lore.push(Root {
                    id: candidate,
                    gloss: concept.gloss.clone(),
                    class: concept.class,
                    register: Register::Lore,
                    roles: vec!["lore".to_string()],
                });
                break;
            }
            salt += 1;
        }
    }
    lore
}

fn invent_root(gloss: &str, salt: u64) -> String {
    let mut rng = Rng::new(fnv1a(gloss.as_bytes()) ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let onset = if rng.index(10) < 8 {
        ONSET_CLUSTERS[rng.index(ONSET_CLUSTERS.len())]
    } else {
        SINGLE_ONSETS[rng.index(SINGLE_ONSETS.len())]
    };
    // Simple vowels dominate; a diphthong is roughly one root in five, which
    // matches the texture of the hand-written inventory.
    let vowel = if rng.index(5) == 0 {
        VOWELS[5 + rng.index(VOWELS.len() - 5)]
    } else {
        VOWELS[rng.index(5)]
    };
    let coda = CODAS[rng.index(CODAS.len())];
    format!("{onset}{vowel}{coda}")
}

fn load_lore_words(
    src: &str,
    roots: &[Root],
    affixes: &[Affix],
    name_roots: &[String],
) -> Result<Vec<Root>, LexError> {
    let rows = data_rows("lore_words.psv", src, 3)?;
    let mut words = Vec::with_capacity(rows.len());
    let mut ids = HashSet::new();
    let mut glosses = HashSet::new();
    for (line, cells) in rows {
        let id = cells[0].to_string();
        if id.len() < 2 || id.len() > 10 || !is_legal_romanization(&id) {
            return Err(error(
                "lore_words.psv",
                line,
                format!("lore word `{id}` is not legal Perpish"),
            ));
        }
        if !ids.insert(id.clone()) {
            return Err(error(
                "lore_words.psv",
                line,
                format!("duplicate lore word `{id}`"),
            ));
        }
        if roots.iter().any(|root| root.id == id)
            || affixes.iter().any(|affix| affix.id == id)
            || name_roots.iter().any(|stem| stem == &id)
        {
            return Err(error(
                "lore_words.psv",
                line,
                format!("lore word `{id}` is already a word"),
            ));
        }
        let gloss = cells[1];
        if gloss.is_empty() {
            return Err(error(
                "lore_words.psv",
                line,
                format!("lore word `{id}` has no gloss"),
            ));
        }
        if !glosses.insert(gloss.to_ascii_lowercase()) {
            return Err(error(
                "lore_words.psv",
                line,
                format!("duplicate lore gloss `{gloss}`"),
            ));
        }
        let class_cell = cells[2];
        let class = RootClass::parse(class_cell).ok_or_else(|| {
            error(
                "lore_words.psv",
                line,
                format!("lore word `{id}` has unknown class `{class_cell}`"),
            )
        })?;
        words.push(Root {
            id,
            gloss: gloss.to_string(),
            class,
            register: Register::Lore,
            roles: vec!["lore".to_string()],
        });
    }
    Ok(words)
}

const SINGLE_ONSETS: &[&str] = &[
    "p", "b", "t", "d", "k", "g", "m", "n", "f", "v", "s", "z", "sh", "ch", "h", "l", "r", "w",
    "y", "j",
];

pub fn load_frames(src: &str) -> Result<Vec<Frame>, LexError> {
    let rows = data_rows("frames.psv", src, 3)?;
    let mut frames = Vec::with_capacity(rows.len());
    let mut ids = HashSet::new();
    for (line, cells) in rows {
        let id = cells[0].to_string();
        if id.is_empty() {
            return Err(error("frames.psv", line, "frame has no id"));
        }
        if !ids.insert(id.clone()) {
            return Err(error(
                "frames.psv",
                line,
                format!("duplicate frame id `{id}`"),
            ));
        }
        let slots: Vec<Slot> = cells[1]
            .split_whitespace()
            .map(|slot| {
                Slot::parse(slot).ok_or_else(|| {
                    error(
                        "frames.psv",
                        line,
                        format!("frame `{id}` has unknown slot `{slot}`"),
                    )
                })
            })
            .collect::<Result<_, _>>()?;
        if slots.is_empty() {
            return Err(error(
                "frames.psv",
                line,
                format!("frame `{id}` has no slots"),
            ));
        }
        let weight_cell = cells[2];
        let weight: u32 = weight_cell.parse().map_err(|_| {
            error(
                "frames.psv",
                line,
                format!("frame `{id}` has bad weight `{weight_cell}`"),
            )
        })?;
        if weight == 0 {
            continue;
        }
        frames.push(Frame { id, slots, weight });
    }
    if frames.is_empty() {
        return Err(error("frames.psv", 1, "no weighted frames"));
    }
    Ok(frames)
}

#[derive(Clone, Debug)]
pub struct Lexicon {
    pub roots: Vec<Root>,
    /// Phrase-layer roots: generated from the concept batches, plus the fixed
    /// words in `data/lore_words.psv`. They are not in `roots`, so they never
    /// enter the naming pool or re-roll a token name.
    pub lore_roots: Vec<Root>,
    pub affixes: Vec<Affix>,
    pub frames: Vec<Frame>,
    /// Name-only stems: pronounceable, gloss-free bases for the names that are
    /// not words. They never fill a frame slot; only the name generator and
    /// the phrase layer's proper nouns reach them.
    pub name_roots: Vec<String>,
}

impl Lexicon {
    pub fn embedded() -> &'static Self {
        &EMBEDDED
    }

    pub fn from_sources(roots: &str, affixes: &str, frames: &str) -> Result<Self, LexError> {
        Self::from_sources_with_name_roots(roots, affixes, frames, "")
    }

    pub fn from_sources_with_name_roots(
        roots: &str,
        affixes: &str,
        frames: &str,
        name_roots: &str,
    ) -> Result<Self, LexError> {
        Self::from_sources_with_lore(roots, "", affixes, frames, name_roots)
    }

    pub fn from_sources_with_lore(
        roots: &str,
        concepts: &str,
        affixes: &str,
        frames: &str,
        name_roots: &str,
    ) -> Result<Self, LexError> {
        Self::from_lore_batches(
            roots,
            &[("concepts.psv", concepts)],
            affixes,
            frames,
            name_roots,
            "",
        )
    }

    /// Load one or more named concept batches in order. The names label parse
    /// errors, so a bad row in a second batch reports its own line.
    fn from_lore_batches(
        roots: &str,
        concept_batches: &[(&'static str, &str)],
        affixes: &str,
        frames: &str,
        name_roots: &str,
        lore_words: &str,
    ) -> Result<Self, LexError> {
        let roots = load_roots(roots)?;
        let affixes = load_affixes(affixes)?;
        let frames = load_frames(frames)?;
        let name_roots = if name_roots.trim().is_empty() {
            Vec::new()
        } else {
            load_name_roots(name_roots, &roots, &affixes)?
        };
        let mut concepts = Vec::new();
        for (source, src) in concept_batches {
            if !src.trim().is_empty() {
                concepts.extend(load_concepts(src, source)?);
            }
        }
        let hand_written = if lore_words.trim().is_empty() {
            Vec::new()
        } else {
            load_lore_words(lore_words, &roots, &affixes, &name_roots)?
        };
        let mut lore_roots = if concepts.is_empty() {
            Vec::new()
        } else {
            generate_lore_roots(&concepts, &roots, &affixes, &name_roots, &hand_written)
        };
        lore_roots.extend(hand_written);
        let lexicon = Self {
            roots,
            lore_roots,
            affixes,
            frames,
            name_roots,
        };
        lexicon.validate()?;
        Ok(lexicon)
    }

    /// Look up a word root in either the naming inventory or the lore inventory.
    pub fn find_root(&self, id: &str) -> Option<&Root> {
        self.roots
            .iter()
            .find(|root| root.id == id)
            .or_else(|| self.lore_roots.iter().find(|root| root.id == id))
    }

    pub fn common_roots(&self) -> impl Iterator<Item = &Root> {
        self.roots.iter().filter(|root| {
            root.register == Register::Common && root.roles.iter().any(|role| role == "root")
        })
    }

    pub fn affixes_with_role(&self, role: &str) -> impl Iterator<Item = &Affix> + '_ {
        let role = role.to_string();
        self.affixes.iter().filter(move |affix| {
            affix.register == Register::Common
                && affix.roles.iter().any(|candidate| candidate == &role)
        })
    }

    fn validate(&self) -> Result<(), LexError> {
        for frame in &self.frames {
            for slot in &frame.slots {
                let fillable = match slot {
                    Slot::Root
                    | Slot::Body
                    | Slot::Gear
                    | Slot::Food
                    | Slot::Animal
                    | Slot::Loan => self.roots.iter().any(|root| root_matches(*slot, root)),
                    Slot::Dim => self.affixes_with_role("dim").next().is_some(),
                    Slot::Agent => self.affixes_with_role("agent").next().is_some(),
                    Slot::Pej => self.affixes_with_role("pej").next().is_some(),
                };
                if !fillable {
                    let id = &frame.id;
                    return Err(error(
                        "frames.psv",
                        1,
                        format!("frame `{id}` has a slot with no filler"),
                    ));
                }
            }
            let is_loan = frame.slots.contains(&Slot::Loan);
            let is_compound = frame
                .slots
                .iter()
                .any(|slot| matches!(slot, Slot::Body | Slot::Gear | Slot::Food | Slot::Animal));
            let has_root = frame.slots.contains(&Slot::Root);
            if is_loan && (has_root || is_compound) {
                let id = &frame.id;
                return Err(error(
                    "frames.psv",
                    1,
                    format!("frame `{id}` mixes a loan with a root"),
                ));
            }
        }
        Ok(())
    }
}

static EMBEDDED: LazyLock<Lexicon> = LazyLock::new(|| {
    Lexicon::from_lore_batches(
        ROOTS_PSV,
        &[
            ("concepts.psv", CONCEPTS_PSV),
            ("concepts2.psv", CONCEPTS2_PSV),
        ],
        AFFIXES_PSV,
        FRAMES_PSV,
        NAME_ROOTS_PSV,
        LORE_WORDS_PSV,
    )
    .unwrap_or_else(|error| panic!("perpish lexicon failed to load: {error}"))
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_lexicon_loads() {
        let lexicon = Lexicon::embedded();
        assert!(lexicon.common_roots().count() >= 20);
        assert!(!lexicon.frames.is_empty());
        assert!(lexicon.name_roots.len() >= 300);
    }

    #[test]
    fn name_roots_are_unique_and_shaped() {
        let lexicon = Lexicon::embedded();
        let mut seen = HashSet::new();
        for stem in &lexicon.name_roots {
            assert!(seen.insert(stem.clone()), "{stem} is duplicated");
            assert!(
                validate::is_valid(&morphology::capitalize(stem)),
                "{stem} failed the name gate"
            );
        }
    }

    #[test]
    fn name_roots_never_collide_with_a_word() {
        let lexicon = Lexicon::embedded();
        let stems: HashSet<&str> = lexicon.name_roots.iter().map(String::as_str).collect();
        for root in &lexicon.roots {
            assert!(!stems.contains(root.id.as_str()), "{} is a root", root.id);
            for affix in &lexicon.affixes {
                let word = morphology::suffix(root, affix);
                assert!(!stems.contains(word.as_str()), "{word} is a word");
            }
        }
        for first in &lexicon.roots {
            for second in &lexicon.roots {
                let word = morphology::compound(first, second);
                assert!(!stems.contains(word.as_str()), "{word} is a compound");
            }
        }
    }

    #[test]
    fn a_name_root_that_is_a_word_is_refused() {
        let roots = load_roots(ROOTS_PSV).expect("roots");
        let affixes = load_affixes(AFFIXES_PSV).expect("affixes");
        let error = load_name_roots("id\nharn\n", &roots, &affixes).expect_err("a word");
        assert!(
            error.message.contains("already a word"),
            "{}",
            error.message
        );
    }

    #[test]
    fn every_root_is_legal_perpish() {
        for root in &Lexicon::embedded().roots {
            assert!(
                is_legal_romanization(&root.id),
                "{} is not legal Perpish",
                root.id
            );
        }
    }

    #[test]
    fn reserved_roots_are_not_common() {
        let lexicon = Lexicon::embedded();
        for root in lexicon
            .roots
            .iter()
            .filter(|root| root.register != Register::Common)
        {
            assert!(
                !lexicon.common_roots().any(|common| common.id == root.id),
                "{} leaked into the common register",
                root.id
            );
        }
    }

    #[test]
    fn duplicate_root_is_refused() {
        let roots = "\
id|gloss|class|register|roles
vek|cell|lab|common|root
vek|vat|lab|common|root
";
        let error = load_roots(roots).expect_err("duplicate root should fail");
        assert!(error.message.contains("duplicate"));
    }

    #[test]
    fn unknown_register_is_refused() {
        let roots = "\
id|gloss|class|register|roles
vek|cell|lab|martian|root
";
        let error = load_roots(roots).expect_err("unknown register should fail");
        assert!(error.message.contains("register"));
    }

    #[test]
    fn the_lore_inventory_is_separate_and_legal() {
        let lexicon = Lexicon::embedded();
        assert_eq!(lexicon.roots.len(), 401);
        assert_eq!(lexicon.common_roots().count(), 350);
        assert_eq!(lexicon.lore_roots.len(), 1898);

        let mut ids = HashSet::new();
        for root in lexicon.roots.iter().chain(lexicon.lore_roots.iter()) {
            assert!(ids.insert(root.id.clone()), "duplicate root `{}`", root.id);
            assert!(
                is_legal_romanization(&root.id),
                "illegal root `{}`",
                root.id
            );
        }
        for root in &lexicon.lore_roots {
            assert_eq!(root.register, Register::Lore);
            assert!(!lexicon.name_roots.contains(&root.id));
            assert!(lexicon.find_root(&root.id).is_some());
        }
    }

    #[test]
    fn hand_written_lore_words_are_fixed() {
        let lexicon = Lexicon::embedded();
        for (id, gloss, class) in [
            ("jeet", "leave", RootClass::Action),
            ("jeeter", "one who leaves", RootClass::Faction),
            ("bags", "net wealth", RootClass::Coin),
            ("mint", "create a clone / minted coin", RootClass::Action),
            ("yield", "return on a stake / crop yield", RootClass::Coin),
        ] {
            let root = lexicon.find_root(id).expect("hand-written word is missing");
            assert_eq!(root.gloss, gloss);
            assert_eq!(root.class, class);
            assert_eq!(root.register, Register::Lore);
        }
        for word in ["mint", "yield"] {
            assert!(
                lexicon
                    .roots
                    .iter()
                    .chain(lexicon.lore_roots.iter())
                    .all(|root| root.gloss.to_ascii_lowercase() != word),
                "a second root still carries the gloss `{word}`"
            );
        }
        assert!(
            lexicon.common_roots().all(
                |root| !["jeet", "jeeter", "bags", "mint", "yield"].contains(&root.id.as_str())
            ),
            "a hand-written lore word entered the naming pool"
        );
    }

    #[test]
    fn the_community_manager_has_its_own_word() {
        let lexicon = Lexicon::embedded();
        let root = lexicon.find_root("nemgob").expect("`nemgob` is missing");
        assert_eq!(root.gloss, "aggressive community manager");
        assert_eq!(root.class, RootClass::Faction);
        assert_eq!(root.register, Register::Lore);
        for borrowed in ["cm", "mod"] {
            assert!(
                lexicon.find_root(borrowed).is_none(),
                "`{borrowed}` was borrowed; the persona is `nemgob`"
            );
        }
        assert!(
            lexicon.common_roots().all(|root| root.id != "nemgob"),
            "`nemgob` entered the naming pool"
        );
    }

    #[test]
    fn the_first_crypto_wave_is_fixed() {
        let lexicon = Lexicon::embedded();
        for (id, gloss, class) in [
            ("burn", "decommission", RootClass::Action),
            ("stake", "bind to a contract", RootClass::Action),
            ("floor", "minimum price", RootClass::Coin),
            ("grail", "prized specimen", RootClass::Object),
            ("rekt", "ruined", RootClass::Quality),
            ("anon", "nameless one", RootClass::Faction),
            ("degen", "reckless one", RootClass::Faction),
            ("fud", "doubt and alarm", RootClass::Quality),
            ("shill", "false praise", RootClass::Action),
            ("flip", "resell", RootClass::Action),
        ] {
            let root = lexicon.find_root(id).expect("first-wave word is missing");
            assert_eq!(root.gloss, gloss);
            assert_eq!(root.class, class);
            assert_eq!(root.register, Register::Lore);
        }
        assert!(
            lexicon.common_roots().all(|root| ![
                "burn", "stake", "floor", "grail", "rekt", "anon", "degen", "fud", "shill", "flip"
            ]
            .contains(&root.id.as_str())),
            "a first-wave word entered the naming pool"
        );
    }

    #[test]
    fn the_second_crypto_wave_is_fixed() {
        let lexicon = Lexicon::embedded();
        for (id, gloss, class) in [
            ("rug", "abandon", RootClass::Action),
            ("kop", "buy", RootClass::Action),
            ("normi", "outsider", RootClass::Faction),
            ("trait", "inherited mark", RootClass::Quality),
            ("lore", "backstory", RootClass::Faction),
            ("unlok", "release from the lab", RootClass::Action),
            ("airdrop", "free distribution", RootClass::Action),
        ] {
            let root = lexicon.find_root(id).expect("second-wave word is missing");
            assert_eq!(root.gloss, gloss);
            assert_eq!(root.class, class);
            assert_eq!(root.register, Register::Lore);
        }
    }
}
