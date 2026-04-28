# Morphema

Morphema is a Rust library for morphological vocabulary transfer. It models words as reusable meaning-bearing parts — roots, prefixes, suffixes, inflections, compounds, allomorphs, and false friends — so learners can infer unfamiliar words from pieces they already know.

The tournament slot for this build was **Rust + library**. The crate therefore focuses on a reusable domain engine; a small CLI demo is included only to smoke-test the library and show the output shape.

## What it does

- Greedy longest-match segmentation over a local morpheme table
- Variant/allomorph normalization such as `in-` → `im-`, `il-`, `ir-`
- False-friend and semantic-drift warnings (`inflammable`, `awful`)
- Transfer prompts that ask learners to infer meaning from known parts
- Productivity scoring from practice attempts, successes, and false alarms
- Word-family clustering by shared roots or affixes
- High-yield study suggestions for morphemes that unlock many words
- Printable study sheets that work without the app

## Install

```bash
cargo add morphema
```

From this repository:

```bash
cargo build --release
cargo test
```

## Library example

```rust
use morphema::{MorphemaEngine, VocabularyWord};

let mut engine = MorphemaEngine::starter();
engine.add_word(VocabularyWord::new("biology", "study of life"));
engine.add_word(VocabularyWord::new("biography", "life writing"));

let segmentation = engine.segment("biology");
assert!(segmentation.literal_construction.contains("bio = life"));

let family = engine.word_family("bio");
assert_eq!(family.members, vec!["biography".to_string(), "biology".to_string()]);
```

## CLI demo

```bash
cargo run -- segment biology
cargo run -- prompt biography
cargo run -- sheet "biology,study of life" "audible,able to hear"
```

Example output:

```text
biology
bio = life + logy = study or discourse
confidence: 91%
```

## Architecture

- `MorphemeTable` stores canonical morphemes and aliases/variants.
- `MorphemaEngine` owns a table, vocabulary words, and transfer attempts.
- `Segmentation` reports ordered parts, confidence, warnings, and a literal construction.
- `TransferPrompt`, `WordFamily`, and `StudySuggestion` are library-facing outputs that can be rendered by a CLI, web app, worksheet generator, or tutor dashboard.

The starter table is intentionally small and editable; Morphema is not a dictionary scraper or AI tutor. Users or downstream apps can insert their own morpheme entries for medical terminology, test prep, classroom vocabulary, or language hobby work.

## Test command

```bash
cargo test
```

The suite includes unit tests for the morphology engine and integration tests for the demo CLI.
