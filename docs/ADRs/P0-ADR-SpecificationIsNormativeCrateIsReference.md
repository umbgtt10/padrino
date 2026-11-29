# P0-ADR-SpecificationIsNormativeCrateIsReference

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P0 (axiom)

## Context

padrino's consumers run on boards and on hosts, inside four protocols, and may one day be written in more than one
language. A definition that lives only in Rust is one implementation's behaviour, its bugs included, and a second
implementation has nothing to be checked against. For a bookkeeper that checks signatures, that includes the bytes
each signature covers.

## Decision

padrino is specified as a standard component, in a versioned `spec/` written first and by hand:
- a JSON Schema data model;
- a JSON decision table;
- normative prose, which also states the bytes every signature covers and a toy scheme;
- JSON conformance vectors.

The `padrino` crate is one implementation of it. Where the two disagree, the specification is right and the crate
has a bug.

## Forcing constraints / Evidence

| because | the specification needs |
|---|---|
| no wire types | no encoding but the statements a signature covers, which it states |
| no clock | no temporal logic |
| a registry, not a state machine | only a data model and one total function over a decision table |
| cryptography injected | a toy scheme, so the vectors run with nothing real to stub |

Nothing of padrino was built before it, so the specification came first.

## Rejected alternatives

**The Rust crate as the definition.** Rejected: tests in one language are not consumable by another.

**Vectors exported from the crate's tests.** Rejected: the crate becomes the source the specification is drawn from.

**Vectors signed with a real scheme.** Rejected: an implementation would need that scheme to run them, and a reader
could not check a signature by eye ([P1-ADR-ConformanceOnAToyScheme](P1-ADR-ConformanceOnAToyScheme.md)).

**u64 as JSON numbers.** Rejected: many JSON parsers read numbers as 64-bit floats, exact only to 2⁵³.

## Consequences

| part | form | says |
|---|---|---|
| the data model | JSON Schema | every command, receipt, output, rejection, failure and the checkpoint |
| the matrix | `matrix.json`, a decision table | the rows in check order, each a named situation and its output |
| the semantics | `SPEC.md`, normative prose | each situation's meaning, the statements, the toy scheme, totality, determinism |
| conformance | `vectors/*.json` | `(origin, commands) → (receipts, final state)`, each vector naming its rows |

Every u64 is a string of decimal digits; every byte string -- a key, a signature, a digest -- a string of lowercase
hexadecimal digits.

The crate never reads the specification; the specification's model is a second implementation
([P1-ADR-IndependentModelOfTheSpecification](P1-ADR-IndependentModelOfTheSpecification.md)). Released vectors are
never removed or edited but to correct a defect, and then withdrawn openly
([P1-ADR-TheEvidenceShapesAreLeftOpen](P1-ADR-TheEvidenceShapesAreLeftOpen.md)).

## Enforcement

- The conformance tests run every vector, against the model and the crate.
- Every vector validates against the schema.
- Every row of `matrix.json` is exercised by at least one vector.

## Related

beggar's, faction's and cartel's ADRs of the same name.
