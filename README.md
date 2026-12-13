# Semantic Gateway

In-memory simulation of a fictional subscription business. Foundation is a
deterministic rule engine; v1.0 adds natural-language interpretation without
weakening business authority.

**Business rules** (self-contained operational rules):
[`docs/business-rules.md`](./docs/business-rules.md)

**Project requirements** (acceptance, scenarios, semantic gates):
[`semantic-gateway-foundation-v1-requirements.md`](./semantic-gateway-foundation-v1-requirements.md)

## Status

CLI loads a canned customer by handle. `billing view` and `account update` use
the in-memory store (with ACC-001 / ACC-003). Other services are not implemented
yet.

## Layout

```text
data/customers/             alex.json, jordan.json, sam.json
src/
  commands/                 CLI prompt, clap one-shot, navigation tree/
  services/                 one run() file per operation (domain folders)
  domain/                   entity types, outcomes, structural validation
  store/                    simulation state, inspect, mutate, reset
  customers/                JSON load by handle → domain/store
  rules/                    ACC-001, ACC-003 (more as services land)
  lib.rs
  main.rs
tests/foundation/           one file per end-to-end flow
```

Call direction: `commands → services → domain + rules + store` (customers feed store).

One file per responsibility.

## Canned customers

| Handle | Setup |
|---|---|
| `alex` | Active account, no subscription, no charges |
| `jordan` | Active Basic subscription, one recent settled charge |
| `sam` | Locked account (unverified), Premium subscription, one charge |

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

Foundation flows: `cargo test --test foundation`.

## CLI

```text
./scripts/run alex
./scripts/run jordan
./scripts/run sam billing view
```

`./scripts/run` treats the first arg as a customer handle when `data/customers/{handle}.json` exists.

Equivalent with cargo:

```text
cargo run -- --customer jordan
cargo run -- --customer sam billing view
```

Default customer is `alex` if omitted.

Navigation: enter a group (`billing`), run a leaf (`view`), `back` / `..`, `help`, `quit`.

```text
# show charges
./scripts/run jordan billing view

# update profile (alex); sam is locked → ACC-001 reject
./scripts/run alex account update --email alex.new@example.test
./scripts/run sam account update --name "Sam"
```

In the prompt: `billing` → `view`, or `account` → `update email someone@example.test`.

Command tree: `billing` · `subscription` · `account` · `support` (dispute / refund / subscription).

## Milestones

1. **Foundation** — deterministic simulation, no AI (F1–F8).
2. **v1.0** — natural-language interaction on the same rules (V9–V12).
