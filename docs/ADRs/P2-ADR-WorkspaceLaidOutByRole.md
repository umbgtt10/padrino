# P2-ADR-WorkspaceLaidOutByRole

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P2 (structural)

## Context

The workspace holds the specification, the library, its model, an adapter, the packages that check them, and the
crate that runs the gates. Each role is held to different gates. faction, beggar and cartel lay theirs out by role.

## Decision

| directory | holds | package |
|---|---|---|
| `spec/` | the specification | -- |
| `crates/core/` | the library | `padrino`, published |
| `crates/spec-model/` | the specification's model | `padrino-spec-model` |
| `crates/ed25519/` | the Ed25519 adapter | `padrino-ed25519` |
| `validation/toy-scheme/` | the specification's toy scheme, as capabilities | `padrino-toy-scheme` |
| `validation/ladder/` | the testing ladder's scenario tiers | `padrino-ladder` |
| `validation/core-validation/` | the cluster simulation | `padrino-core-validation` |
| `validation/memory/` | the memory tier | `padrino-memory` |
| `xtask/` | the gates | `xtask` |

## Forcing constraints / Evidence

The gates name the library: CRAP, coverage, mirrored tests and file risk measure `crates/`, and the duplication gate
scans it alone.

## Rejected alternatives

**The adapter inside the crate, behind a feature.** Rejected: the crate would carry a dependency, and a feature
would be a scheme wired in ([P0-ADR-CryptographyIsInjectedByCapability](P0-ADR-CryptographyIsInjectedByCapability.md)).

## Consequences

Packages reach the specification and the README two directories up. Only `padrino` is published in 0.2.0; whether
`padrino-ed25519` is, and when, is the owner's.

## Enforcement

The workspace manifest's members; `dry4rust.toml` scans `crates/` only.

## Related

beggar's, faction's and cartel's ADRs of the same name.
