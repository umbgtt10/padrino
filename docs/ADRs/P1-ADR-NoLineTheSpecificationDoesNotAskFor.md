# P1-ADR-NoLineTheSpecificationDoesNotAskFor

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

padrino has no socket, file or clock, and its one behavioural dependency, the capabilities, is a trait the vectors
inject with the toy scheme. Every line is reachable from `process`.

## Decision

The crate and its model have 100% coverage from their first function -- no uncovered line, region or function --
under every tier together, and under the conformance vectors alone. Each real adapter is held to 100% under its own
known-answer tests.

## Forcing constraints / Evidence

**The vectors alone are the stronger measure.** A line they never reach is behaviour the specification does not
state. The conformance tier runs every vector with single signatures alone and again with batches, so both ways of
checking are lines the vectors reach.

## Rejected alternatives

**A percentage threshold.** Rejected: a rounded percentage hides the one line that matters.

**Excluding code from measurement.** Rejected: an exclusion is where an untested line would hide.

## Consequences

A new line arrives with the vector that reaches it. Whether each line's effect is asserted is mutation testing's
question, the house's sentinel's.

## Enforcement

The coverage gate in stage 2: `cargo llvm-cov` with every `--fail-uncovered-*` at 0, over every tier, over the
conformance tier alone, and over the Ed25519 adapter's tests.

## Related

beggar's, faction's and cartel's ADRs of the same name.
