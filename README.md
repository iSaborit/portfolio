# Portfolio — Iker Saborit López

Personal portfolio, technical blog, and printable CV built with a **custom Rust static site generator (`site-gen`)** and a **Rust/WebAssembly fuzzy search island (`search-wasm`)**, styled with **Rosé Pine (Dark & Dawn)** and localized in **English (`en`), French (`fr`), Spanish (`es`), and Catalan (`ca`)**.

## Architecture

```text
├── crates/
│   ├── site-gen/      # Custom Rust SSG: typed TOML schemas, pulldown-cmark + syntect,
│   │                  # compile-time Maud HTML templates, link validator, RSS/sitemap, dev server
│   └── search-wasm/   # Rust -> wasm32-unknown-unknown fuzzy search engine for Command Palette (⌘K)
├── data/
│   ├── site.toml      # Invariant site metadata (URLs, emails, tech stacks, IDs)
│   └── locales/       # Strictly-typed UI & CV copy: en.toml, fr.toml, es.toml, ca.toml
├── content/           # Markdown content mirrored by locale (en/, fr/, es/, ca/)
│                      # Translations track canonical EN SHA-256 via `source_hash`
├── assets/            # Modular CSS (Rosé Pine Dark + Dawn + @media print), JS, images
└── scripts/           # WASM build helper
```

## Key Engineering Highlights

- **Zero silent fallbacks**: `data/site.toml`, `data/locales/*.toml`, and Markdown frontmatter are deserialized into strongly-typed Rust structs with `#[serde(deny_unknown_fields)]`. Missing locale keys, mismatched entry IDs, invalid dates, or broken `@/...` internal links fail the build.
- **Compile-time HTML (`maud`)**: XSS-safe templates checked by `rustc`.
- **Zero-JS syntax highlighting**: `syntect` renders semantic CSS classes mapped to Rosé Pine tokens, adapting automatically to both Dark and Dawn themes.
- **i18n parity & staleness tracking**: `site-gen i18n-status` compares every `fr`/`es`/`ca` file's `source_hash` against the canonical `en` SHA-256 fingerprint.
- **Rust/WASM Command Palette (`⌘K`)**: `search-wasm` compiles to `wasm32-unknown-unknown` and loads lazily per locale (`search-index.{lang}.json`).

## Common Commands

```bash
# Validate schemas, internal links, and 100% i18n parity across en/fr/es/ca
cargo run -p site-gen -- check --strict-i18n

# Inspect canonical EN hashes and check for missing/stale translations
cargo run -p site-gen -- i18n-status

# Start local dev server with auto-rebuild on save (http://127.0.0.1:8080)
cargo run -p site-gen -- serve

# Build production site into ./public (optionally build WASM first)
bash scripts/build-wasm.sh
cargo run --release -p site-gen -- build --out public

# Run all unit & integration tests
cargo test --workspace
```
