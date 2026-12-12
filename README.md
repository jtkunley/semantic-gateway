# Semantic Gateway

In-memory simulation of a fictional subscription business. Foundation is a
deterministic rule engine; v1.0 adds natural-language interpretation without
weakening business authority.

**Business rules** (self-contained operational rules):
[`docs/business-rules.md`](./docs/business-rules.md)

**Project requirements** (acceptance, scenarios, semantic gates):
[`semantic-gateway-foundation-v1-requirements.md`](./semantic-gateway-foundation-v1-requirements.md)

## Status

CLI loads JSON scenario fixtures into the in-memory store on startup. Service
handlers are still log-only. Rules come next.

## Layout

```text
data/scenarios/             sc-01.json, sc-02.json, …
src/
  commands/                 CLI prompt, clap one-shot, navigation tree/
  services/                 one run() file per operation (domain folders)
  domain/                   entity types, outcomes, structural validation
  store/                    simulation state, inspect, mutate, reset
  scenarios/                JSON load → domain/store
  lib.rs
  main.rs
```

**Planned** (create when filling in real code): `rules/`, `tests/foundation/`.  
Call direction: `commands → services → domain + rules + store` (scenarios feed store).

One file per responsibility.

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

Interactive prompt (default loads `data/scenarios/sc-01.json`):

```text
./scripts/run
cargo run -- --scenario sc-02
```

Navigation: enter a group (`billing`), run a leaf (`view`), `back` / `..`, `help`, `quit`.

One-shot (handlers log only for now):

```text
cargo run -- billing view
cargo run -- --scenario sc-02 billing view
```

Command tree: `billing` · `subscription` · `account` · `support` (dispute / refund / subscription).

## Milestones

1. **Foundation** — deterministic simulation, no AI (F1–F8).
2. **v1.0** — natural-language interaction on the same rules (V9–V12).
