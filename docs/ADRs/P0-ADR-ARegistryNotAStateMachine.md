# P0-ADR-ARegistryNotAStateMachine

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P0 (axiom)

## Context

A bookkeeper is either a state machine, whose stage decides what it accepts, or a registry, whose every answer
follows from the command and the records it reads. faction is the first; beggar and cartel are the second.

## Decision

padrino is a registry. Its state is:
- the authorities it trusts;
- the epochs, each with its set and how it was established;
- the admissions, each credential presented and its answer, under a bound when given;
- the members revoked;
- the verified claims, given a retention;
- the group keys transcripts hold for the next epoch.

It has no stage. Every output is a function of the command, the records the command reads, and what the injected
capabilities answer.

## Forcing constraints / Evidence

**Nothing waits for anything.** A credential is checked when it is presented, a claim when it is asked about; no
command is admissible only after another, beyond what the records hold: an epoch is certified over the epoch before
it, a credential names an epoch that is held.

**A decision table holds a registry whole.** Each command's rows read the command and the records; the matrix is the
specification, and a stage label would do no work in it.

## Rejected alternatives

**Stages:** founding, running, rotating. Rejected: each would be a label that the epochs held already say.

## Consequences

Tested by invariants and a decision table, not by transition coverage
([P2-ADR-TestingLadder](P2-ADR-TestingLadder.md)). A command naming one epoch reads that epoch, the authorities, the
revocations, the transcripts and the verified claims, and nothing else.

## Enforcement

The decision table in `spec/matrix.json`: every row's situation reads the command and the records alone.

## Related

beggar's and cartel's ADRs of the same name.
