# Semantic Gateway

In-memory simulation of a fictional subscription business. Foundation is a
deterministic rule engine; v1.0 adds natural-language interpretation without
weakening business authority.

**Business rules** (self-contained operational rules):
[`docs/business-rules.md`](./docs/business-rules.md)

**Project requirements** (acceptance, scenarios, semantic gates):
[`semantic-gateway-foundation-v1-requirements.md`](./semantic-gateway-foundation-v1-requirements.md)

## Status

Commands + services scaffolding. Service bodies are empty (log only).

## Layout

```text
src/
  commands/                 CLI prompt, navigation tree, clap one-shot
  services/
    billing/                view, dispute, refund
    subscription/           activate, change, cancel
    account/                update, lock, restore
    support/
      dispute/              begin_review, approve, reject, resolve
      refund/               assess, complete
      subscription/         suspend, restore
  lib.rs
  main.rs
```

One file per service handler (`run()`). Later: domain entities, rules, scenarios/store.

## Prerequisites

- Rust via Homebrew `rustup` + stable toolchain (`rustc` / `cargo` 1.100+).
- Shell PATH should include `/opt/homebrew/opt/rustup/bin` (added to `~/.zprofile`).

## Scripts

From the repo root:

```text
./scripts/install   # stable toolchain, rustfmt, clippy, cargo fetch
./scripts/build     # cargo build  (extra args forwarded)
./scripts/test      # cargo test   (extra args forwarded)
./scripts/run       # cargo run -- (extra args forwarded)
```

## CLI

Interactive prompt (default):

```text
./scripts/run
# or: cargo run
```

Navigation: enter a group (`billing`), run a leaf (`view`), `back` / `..`, `help`, `quit`.

One-shot (handlers log only for now):

```text
cargo run -- billing view
cargo run -- support dispute begin-review
```

Command tree: `billing` · `subscription` · `account` · `support` (dispute / refund / subscription).

## Milestones

1. **Foundation** — deterministic simulation, no AI (F1–F8).
2. **v1.0** — natural-language interaction on the same rules (V9–V12).
