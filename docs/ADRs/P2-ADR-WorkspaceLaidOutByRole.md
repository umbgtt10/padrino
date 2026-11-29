# P2-ADR-WorkspaceLaidOutByRole

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P2 (structural)
- **Amended:** 2026-11-29 -- padrino ships no adapter: the cryptography a deployment injects is its implementer's choice (the owner's word).

## Context

The workspace holds the specification, the library, its model, the packages that check them, and the crate that
runs the gates. Each role is held to different gates. faction, beggar and cartel lay theirs out by role.

## Decision

| directory | holds | package |
|---|---|---|
| `spec/` | the specification | -- |
| `crates/core/` | the library | `padrino`, published |
| `crates/spec-model/` | the specification's model | `padrino-spec-model` |
| `validation/toy-scheme/` | the specification's toy scheme, as capabilities | `padrino-toy-scheme` |
| `validation/ladder/` | the testing ladder's scenario tiers | `padrino-ladder` |
| `validation/core-validation/` | the cluster simulation | `padrino-core-validation` |
| `validation/memory/` | the memory tier | `padrino-memory` |
| `xtask/` | the gates | `xtask` |

## Forcing constraints / Evidence

The gates name the library: CRAP, coverage, mirrored tests and file risk measure `crates/`, and the duplication gate
scans it alone.

## Rejected alternatives

**An adapter in the workspace**, an Ed25519 crate of its own or a feature of the crate. Rejected: which cryptography
a deployment injects, and the crates and licences it comes with, are its implementer's choice, not padrino's; a feature
would also be a scheme wired in ([P0-ADR-CryptographyIsInjectedByCapability](P0-ADR-CryptographyIsInjectedByCapability.md)).

## Consequences

Packages reach the specification and the README two directories up. Only `padrino` is published in 0.2.0.

## Enforcement

The workspace manifest's members; `dry4rust.toml` scans `crates/` only.

## Related

beggar's, faction's and cartel's ADRs of the same name.
