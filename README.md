# defrag partners

Public crates for the projects defrag builds with partners — the parts of a
partner's world that are meant to be built on. Each partner has a directory;
each crate sits beneath it.

| Crate | What it is |
|---|---|
| [`perps/perpish`](perps/perpish) | Perpish, the language of PERPS: phonology, morphology, a 2,299-root lexicon, a phrase grammar and a deterministic name generator. |

The guide to Perpish — a ten-minute lesson, the grammar and the generated
dictionary — is the Perpish book in
[`docs-and-strategy`](https://github.com/defrag-au/docs-and-strategy/tree/main/books/perpish).

## Using a crate

The crates are not published to crates.io. Pin one by git revision:

```toml
[dependencies]
perpish = { git = "https://github.com/defrag-au/partners", rev = "…" }
```

For local work beside a checkout, a `[patch."https://github.com/defrag-au/partners"]`
block points the same package at the sibling directory.

The crates here keep to the rule the rest of the org does for shared logic:
pure — no I/O, no wasm-bindgen, no runtime — so the same crate runs in a
Cloudflare worker, a wasm-bindgen page and a macroquad game.

## Building

`flake.nix` provides the toolchain, matched to shared-crates:

```sh
direnv exec . cargo test
direnv exec . cargo clippy --workspace --all-targets -- -D warnings
```

## Licence

- **Code:** MIT OR Apache-2.0, at your option. See [`LICENSE`](LICENSE).
- **Data:** a crate's data carries its own licence beside it. The Perpish
  lexicon (`perps/perpish/data/`) is
  [CC BY 4.0](perps/perpish/data/LICENSE): build on it freely, and credit it.
- **The worlds themselves are not licensed.** A partner's name, artwork,
  characters and trademarks stay with the partner. You may write in Perpish;
  you may not present your work as PERPS.
