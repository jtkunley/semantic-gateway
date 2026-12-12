# Semantic Gateway

In-memory simulation of a fictional subscription business. Foundation is a
deterministic rule engine; v1.0 adds natural-language interpretation without
weakening business authority.

**Business rules** (self-contained operational rules):
[`docs/business-rules.md`](./docs/business-rules.md)

**Project requirements** (acceptance, scenarios, semantic gates):
[`semantic-gateway-foundation-v1-requirements.md`](./semantic-gateway-foundation-v1-requirements.md)

## Status

Layer scaffolding in place. Service handlers and rule/domain bodies are empty
(log-only or stub modules).

## Layout

```text
src/
  commands/                 CLI prompt, clap one-shot, navigation tree/
  services/                 one run() file per operation (domain folders)
  domain/                   entity vocabulary (ids, account, charge, …)
  rules/
    gen/ bil/ sub/ acc/     one file per rule ID
    composition/            CMP-001, CMP-002
    lifecycle/              account, subscription, refund, dispute
  store/                    in-memory state, inspect, mutate, reset
  scenarios/                SC-01..SC-15 fixtures + catalog
  error/                    reject, clarification
  lib.rs
  main.rs
tests/
  foundation/               F-A* acceptance (later)
  support/                  shared fixtures (later)
```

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
