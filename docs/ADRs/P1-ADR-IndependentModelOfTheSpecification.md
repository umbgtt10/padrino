# P1-ADR-IndependentModelOfTheSpecification

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

Every vector's receipts are written by hand, and a hand-written receipt can be wrong; so can a hand-written
statement, the bytes a toy signature carries.

## Decision

The specification has a second implementation in the repository: `padrino-spec-model`, in `crates/spec-model/`.
It is written from the prose and the decision table, independent of the crate, `no_std`, free of unsafe code, and
gated like the library. It writes the statements and checks the toy scheme itself. The vectors are checked against
it before the crate runs them; the crate is checked against it over command sequences no vector holds.

## Forcing constraints / Evidence

**Independent of the crate, or worthless.** A model that shares the crate's types, or its statement writer, shares
its mistakes. It depends on nothing of `padrino`, and takes and answers commands in the specification's encoding.

**The specification's shape, not the crate's.** The model reads the rows from `spec/matrix.json` and owns only what
the prose gives each: the situation, the change, what the output carries.

## Rejected alternatives

**The crate as the judge of its own vectors.** Rejected: it would agree with its own mistakes.

## Consequences

The exhaustive matrix and property tiers compare the crate with the model, receipt by receipt, in the specification's
encoding.

## Enforcement

- `cargo deny`'s bans refuse `padrino` to the model.
- The model's conformance tier; the crate against the model in the matrix and property tiers.

## Related

beggar's, faction's and cartel's ADRs of the same name.
