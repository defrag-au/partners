# Perpish

The naming language of Dr. Vape's clones. This crate is the **naming layer** first — phonology, morphology, a curated root lexicon and a deterministic name grammar — with the hooks a future full language needs.

> Dr. Vape's rejects. Prints, but never equal. Some came out with a job; most came out with a grudge.
>
> The lab named them in High Perpish. They renamed each other in Low Perpish. The catalogue keeps the first; they answer to the second.

## Clone names — the token strategy

The marketplace-facing name is **Dr. Vape's filing label** plus a four-character hexadecimal clone reference:

```text
Splekanu 05F7
Kestsari 93AC
Krepsulu 340E
```

The label is the clone **line** — names can repeat like a clone line. The reference is the individual: unique, uppercase hex, and drawn from a seeded permutation of `0..=0xFFFF`, so it never reveals mint order. Kryten 2X4B-523P is the reference; ours is four hex digits.

```sh
direnv exec . cargo run -p perpish --example clone_names -- --count 500 --seed 1
```

- `PerpishCloneBook` is the chosen path. A label is one common root plus one **filing stem** (99%), or a bare root (1%). No loans, no semantic compounds and no loan-plus-stem strings — English loanwords read as a different language beside the filing layer.
- A bare root is an **unfiled** Perp: the lab never got to it, so it carries its Low name and nothing else — no role code, no serial. Roots are dealt one each from a shuffled permutation, so the unfiled are unique by name alone while the pool lasts. At 1% that is about one in a hundred, and the 142-root pool is nowhere near exhausted.
- 2,651 distinct bases across 5,000 tokens, so a base repeats about twice. The reference is what makes a filed name unique; an unfiled one is unique by its root.
- 65,536 references; 5k uses 7.6%, and 65,536 is the hard ceiling. The base name can repeat; the reference makes the full name unique.
- `data/base_names.psv` and `CloneNameBook` are the earlier human-name experiment, kept for comparison but not the chosen strategy.
- Call `name_for` in the final token order, after binning, so the same plan and seed reproduce the same names.

## Designations — the Robinhood collection

`Splekanu BL-4471`. A designation is the filing label, the **role** the lab filed the clone under, and a four-digit serial — the `CT-7567` shape, where the letters say what the unit was *for*.

```text
Splekanu IF-9148     Kestdara FN-0817
Nesktuli SC-8813     Gaffmuna WG-1204
```

```sh
direnv exec . cargo run -p perpish --example clone_designations -- --count 500 --seed 1
```

- `DesignationBook` is additive: it calls `PerpishCloneBook::base_for` for the label and deals its own serials and roles, so the hex path and its tests are untouched.
- `data/roles.psv` is `code|name|gloss|weight`. The **name** (`Builder`) is the value the collection emits as a `Role` attribute, so a mission pack derives its axis instead of inventing vocabulary. The **code** (`BL`) is what the designation shows.
- 10,000 serials, shuffled, so nothing reveals mint order. The role stream is salted away from the name stream, so a base name never carries a fixed role.
- The weights are what the lab *intended*: `RJ` Reject at 10, because one in ten came out of the vat without a job.

### The roles

Each role is a job the lab designated a clone for, and the value a mission pack gates on. The share is what the lab *intended*, not what the clones became.

| Code | Role | Share | Intended purpose in the world |
|---|---|---:|---|
| `RJ` | Reject | 10% | Failed the specification and kept anyway. Not a job — a verdict, and with the Builders the largest group in the collection. |
| `BL` | Builder | 10% | Raised the city after the war. Structural work, heavy lifting, the thing Dr. Vape actually made them for. |
| `GR` | Grower | 8% | Food, stock and the living side of the world. Works the ground and the pens; the reason there is anything to eat in the Block. |
| `TC` | Tech | 7% | Keeps the machines alive — Dr. Vape's apparatus, Genovault's gear, Kraasher junk-tech. The only role that understands how any of it works. |
| `SC` | Scribe | 7% | Keeps the record: trial data, lab ledgers, the paper trail the Vape Files are made of. What Genovault covets is what the Scribes hold. |
| `MD` | Medic | 7% | Fixes what came out wrong. The only designated role aimed at the clones themselves rather than the world around them. |
| `RN` | Runner | 7% | Moves things between districts — messages, parcels, contraband. The job the Block needs most and trusts least. |
| `SP` | Sapper | 7% | Goes down for the coin. Caches, vaults and whatever the war left buried; the riskiest work, with the best story attached. |
| `IF` | Influencer | 6% | Works the crowd. The Block's clout economy runs on being watched, and an Influencer is a designated reason to watch. |
| `IN` | Intern | 5% | Counts what is left — inventory, rations, the census. Bureaucracy born the moment the clones started running out of things. |
| `FN` | Fence | 4% | Prices the hustle. Sits between the Runners and the buyers and takes a slice for knowing both. |
| `WD` | Warden | 5% | Keeps the vaults shut. Stands in front of the things the Sappers want and the Fences would sell. |
| `WG` | Wrangler | 6% | Handles the creatures — the Shrimp Juicers and everything else out in the nature. The job that requires going where the Block ends. |
| `ST` | Scout | 5% | Maps what is left. Walks the districts and the ruins and comes back with a picture nobody else has. |
| `SL` | Salvager | 6% | Brings back what was thrown away — strips wrecks, ruins and the dump for anything that still works. Was `SW` Sweeper until 2026-11-28. |

## Perpish language

The token name is now an invented Perpish name plus a clone label. The semantic compound frames below are the **language layer**, not the token shape; token bases deliberately avoid `Turnipsnakk`-style word salad. 1/1 Leaders and hand-authored combos keep their own names; the generator only names the common set.

The naming layer is built so the rest of Perpish can follow:

| Layer | Status |
|---|---|
| `phonology` | inventory, syllable rules, romanization |
| `morphology` | suffix joining, compound linking vowels |
| `lexicon` | naming roots, generated lore roots, fixed lore words, affixes, frames |
| `naming` | weighted frames, seeded selection, uniqueness |
| `orthography` | the relative marker `ʃ`, and `shi` normalisation |
| `phrase` | clauses: SOV, case particles, pronouns, tense, negation, questions, predication, numerals, vocatives, coordination, relative clauses, complement clauses, mood, conditionals |
| `syntax` / `prosody` | future |

`data/roots.psv` is the naming pool: 350 `common` roots, 47 loan words and 4
reserved names. `data/concepts.psv` and `data/concepts2.psv` are the phrase
layer's lore inventory: 1,875 generated roots that never enter a token name.
`data/lore_words.psv` adds twenty-three fixed words for deliberate cognates and
crypto-native vocabulary (`jeet`, `jeeter`, `bags`, `mint`, `yield`, `burn`,
`stake`, `floor`, `grail`, `rekt`, `anon`, `degen`, `fud`, `shill`, `flip`,
`rug`, `kop`, `normi`, `trait`, `lore`, `unlok`, `airdrop`, `nemgob`). The
dictionary has 2,299 roots while the naming pool stays at 350.

## Registers

- **High Perpish / Vault Cant** — the lab's register. Batch designations and official terms; not token names.
- **Common / Low Perpish** — the clones' street creole. The names come from here.
- **Dialects** — Genovault (clinical, polysyllabic), Kraashers (clipped, final stops), AstroSchism (open, sibilant). Reserved in the lexicon; not generated yet.

The common register is deliberately a blend. It should sound like one people, not one faction.

High files and Low clips: the same root takes its class stem in High (`mokna`, *coin*) and stands bare in Low (`mok`). Low marks no plural — the bare root has no stem to carry `-n`, so number comes from a quantifier or the context.

## Phonology

- **Consonants:** `p b t d k g m n ng f v s z sh ch h l r w y j`
- **Vowels:** `a e i o u`, the long `oo`/`ee`, plus `ai au ei ou`
- **Syllables:** `(C)(C)V(C)`. Onsets: single consonants plus `sk sp st spl spr str skr gr kr tr dr br pr fl sl sn gl kl bl pl`. Codas: `k t p g d b m n ng l r s`.
- **Stress:** trochaic, first syllable.
- **Length:** 1–3 syllables, 4–12 letters.
- **Romanization:** ASCII only. `k` for /k/, `s` for /s/, `sh`, `ch`, `ng`; no `q`, `x`, `th`, `dh`, `kh`, `gh`, no apostrophes, no diacritics.

Banned in names: fantasy/transliteration letters, and any canon or crypto vocabulary that would claim a character or break the fiction.

## Morphology

Roots carry a class (`body`, `lab`, `coin`, `defect`, `quality`, `action`, `place`, `faction`, `tool`, `object`, `food`, `animal`, `reserved`) and a register (`common`, `loan`, `high`, or a faction dialect).

The naming suffixes are deliberately a **street layer**, not the grammatical core:

| Suffix | Register |
|---|---|
| `-ub`, `-it`, `-et`, `-ok`, `-bert`, `-let`, `-tle`, `-zle`, `-gle`, `-kle`, `-dle`, `-doo`, `-duff`, `-toes`, `-feet`, `-plop`, `-sokk`, `-o`, `-ee` | diminutive / affectionate |
| `-nik`, `-ster`, `-er` | agentive — "one who…" |
| `-ard`, `-rel`, `-gob`, `-nubb`, `-blob`, `-snakk`, `-womp` | street / pejorative |
| `-ar`, `-om`, `-sk` | collective / place / quality (future, high register) |

The old `-ug`, `-og`, `-ot`, `-ash`, `-orn` and `-el` endings were removed: they were the strongest Orcish and Elvish tells in the first pass.

Compounds use a linking vowel: `a` after a back vowel, `e` after a front vowel, omitted at a vowel seam. `vot` + `grist` → `Vatagrist`; `splik` + `vek` → `Splikevek`.

A consonant repeated at the seam is not doubled: `harn` + `na` → `Harna`, `splik` + `ku` → `Spliku`.

### Filing stems

Every creation is logged under a class, the way a drug is filed under its stem. The stems are Perpish rather than Latin — open syllables against the closed roots, `a e i u` and never `o` — so the filing is audible at the end of the word, and the class is a closed set of 24:

| Stems | Class |
|---|---|
| `-na`, `-tu`, `-sa`, `-li`, `-ku`, `-mu`, `-da`, `-zu`, `-ri`, `-ma`, `-su`, `-gu` | substance, measure, fluid, line, vessel, name, pair, knowing, seed, ground, hand, voice |
| `-muna`, `-tuli`, `-sari`, `-kanu`, `-luma`, `-zuna`, `-dara`, `-kili`, `-nagu`, `-sulu`, `-bata`, `-meru` | stock, trial, series, culture, batch, strain, run, sample, vial, thread, record, lot |

`Splekanu` (spleen-trial), `Krepsulu` (flaw-thread), `Gaffmuna` (error-stock). The class never encodes a trait: two Perps with the same filing are otherwise unrelated, as with Vaultlings.

## Frames

```text
personal        := root dim
street          := root (agent | pej)
body_compound   := root body
gear_compound   := root gear
food_compound   := root food
animal_compound := root animal
loan            := loan dim
designation     := batch "-" serial "-" vial   # High Perpish, metadata only
```

Weights live in `data/frames.psv`: personal 30, street agent 10, street pejorative 10, body compound 15, gear 10, food 10, animal 5, loan 10. The class slots make compounds semantic — `Gubmug` (defect-face), `Mokplunger` (coin-plunger), `Turnipdoo` (turnip-goofy) — instead of the random word-salad of the first pass.

The loan layer is **language-layer only and no longer enters a token name**. It stays in the lexicon because the `loan` frame uses it for the future phrase layer: `plunger`, `balaclava`, `scalpel`, `beaker`, `petri`, `syringe`, `clipboard`, `lanyard`, `barcode`, `stapler`, `gasket`, `valve`, `sprocket`, `gurney`, `vial`, `pipette`, `suture`, `forceps` (`forsep`), `bandage` (`banda`), `tourniquet`, `thermometer` (`termo`), `cuvette`, `peppercorn`. Beside the filing layer a whole English word reads as a second language rather than as a name, so the token path drops it entirely.

## Names that are not words

Not every name is a description. `data/name_roots.psv` is a separate inventory of 500 pronounceable stems with no gloss and no class — names that are not words, the way a real population's names drift free of their etymology. A little over a third of token bases are drawn from it (`LEXICAL_WEIGHT` 65, `OPAQUE_WEIGHT` 35 in `naming.rs`).

An opaque base still files like any other. A filed Perp takes a **one-syllable** class stem and a role — `Vaktikmu BL-4471` — because a two-syllable name root plus a two-syllable filing stem would break the three-syllable ceiling. An unfiled one carries the bare stem, `Vaktik`.

The loader refuses a name root that is already a word: every root id, every root-plus-affix form, every function word, numeral and reserved canon name is checked at startup. The phrase layer treats a name root as a proper noun and refuses it in a common-noun slot — a name is not a word.

## Data

| File | Contents |
|---|---|
| `data/roots.psv` | `id|gloss|class|register|roles` |
| `data/affixes.psv` | `id|gloss|kind|register|roles` |
| `data/frames.psv` | `id|slots|weight` |
| `data/name_roots.psv` | `id` — name-only stems, no gloss, no class |

`gloss` is designer intent, never player-facing. `vap`, `gen`, `kraas` and `ast` are reserved so the generator cannot claim Dr. Vape or a faction.

## Run the taste pass

```sh
# names from the language frames
direnv exec . cargo run -p perpish --example perpish_names -- --count 500 --seed 1
# the token path's opaque share, filed and bare
direnv exec . cargo run -p perpish --example name_origins
# the sentence corpus, read aloud
direnv exec . cargo run -p perpish --example perpish_phrases
```

TSV on stdout, summary on stderr. Read all 500 before the 5k integration; reject anything that reads Orcish, Elvish, French or accidentally English, adjust the inventory, and run it again.

## Integration

The compositor (`hodlcroft/compositor`, which takes this crate by git revision) is the token-naming consumer. Its `[metadata.naming]` block selects `strategy = "clone"` for token names or `strategy = "perpish"` for the language experiment. The generator runs after final IDs; the clone book is dealt in final token order. The stored `Name` is authoritative at `asset_details.json`, export and preview. A hand-authored 1/1 or special keeps its `Name` and is skipped.

The bare-name format is intentional:

```toml
[metadata]
collection_name = "PERPS"
name_format = "{name}"
```

The viewer shows the name as the title and `PERPS #0421` as the subtitle. Marketplaces append the token number themselves, as they do for Vaultlings.

## Licence

The code is MIT OR Apache-2.0. The lexicon in `data/` is
[CC BY 4.0](data/LICENSE): write in Perpish, build tools and games on it, and
credit it. Neither licence covers the PERPS name, artwork or characters.
