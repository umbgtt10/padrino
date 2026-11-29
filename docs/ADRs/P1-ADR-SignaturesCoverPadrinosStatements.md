# P1-ADR-SignaturesCoverPadrinosStatements

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

A signature covers bytes. If the bytes are loosely defined, a signature over an epoch's set could be presented as a
credential, a credential as a claim, a set as another set with its members relabelled.

## Decision

Every signature padrino verifies covers a **statement**, bytes padrino defines and the specification states:
- the seven ASCII bytes `padrino`, then one byte naming the statement: 1 a claim, 2 an epoch's set, 3 a credential;
- then the statement's fields: every u64 as eight bytes, big-endian; every byte string as its length, then its
  bytes; every list as its count, then its items, in canonical order.

| statement | fields |
|---|---|
| a claim | its kind, its digest, its slot when it has one (0.3.0) |
| an epoch's set | the epoch, its members -- each an id and its keys, each key a scheme and its bytes -- its group key when it has one (0.4.0) |
| a credential | the epoch it is presented in, the newcomer, the newcomer's keys |

The protocol signs the statement with its own key; padrino writes it and checks the signature over it.

## Forcing constraints / Evidence

**Domain separation.** The prefix keeps padrino's statements apart from anything else a node's key signs; the tag
keeps them apart from each other.

**Unambiguous.** Fixed widths, lengths and counts give every statement one reading, and canonical order one writing:
members in any order in a command are written in ascending order.

**Every member's id and keys are bound.** A set statement names who holds which key, so a relabelled set is another
statement.

## Rejected alternatives

**The digest alone as the signed message.** Rejected: no domain separation, and a set or a credential has no digest
without a digest capability.

**A digest capability in 0.2.0, the statement hashed first.** Rejected for now: the schemes padrino checks first
hash their messages themselves, and the statement is small. Digests arrive as a capability when a release needs one.

## Consequences

A field a later release adds to a statement is written after the fields this one writes, and only when given, so
every statement 0.2.0 writes is written alike by every later release.

## Enforcement

The vectors: every toy signature carries its statement, so a statement written wrong is a signature refused. The
model writes statements on its own.

## Related

[P1-ADR-ConformanceOnAToyScheme](P1-ADR-ConformanceOnAToyScheme.md).
