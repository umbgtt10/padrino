# P1-ADR-EveryCallIsObserved

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

The log is the record ([P1-ADR-TheLogIsTheRecord](P1-ADR-TheLogIsTheRecord.md)). With the receipt only returned, the
log holds every line only if every call site remembers to write it.

## Decision

padrino is constructed with an `Observer`, through its one constructor, and reports every call to it exactly once,
by the time `process` returns: the command and its receipt. The observer answers nothing.

## Forcing constraints / Evidence

**Reporting at the one exit makes it total by construction.** A command added later is reported without anyone
remembering to.

**Answering nothing keeps padrino a verifier.** An observer that returned something would be a dependency padrino
decides with.

## Rejected alternatives

**A method per kind of output.** Rejected: a second matrix to keep in step with the first.

## Consequences

The observer is boxed, `Box<dyn Observer>`; `NoOpObserver` is provided. The conformance suite runs each vector with
an observer that records, and checks it was told exactly what was answered.

## Enforcement

`process` calls the observer once, after the output is decided and before the receipt is returned; the coverage gate
over the conformance tier alone reaches it.

## Related

beggar's and cartel's ADRs of the same name; faction's `P2-ADR-TotalObservability`.
