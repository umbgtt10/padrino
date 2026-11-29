# P1-ADR-AClaimIsAKindAndADigest

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

What a protocol asks padrino to vouch for differs in every protocol: a block at a height, a server's handshake, the
coin of a round. padrino must neither understand them nor confuse one with another.

## Decision

A claim is a **kind**, a u64 the protocol chooses, and a **digest**, bytes, possibly empty. padrino never interprets
either. Two claims are the same when kind, digest and slot are.

## Forcing constraints / Evidence

**The kind separates what the digest alone would not.** A commit seal and a view change over the same hash are
different claims; the protocol gives them different kinds, and a signature over one never verifies as the other
([P1-ADR-SignaturesCoverPadrinosStatements](P1-ADR-SignaturesCoverPadrinosStatements.md)).

**padrino does not hash.** The digest is what the protocol hashed, by its own digest port, as the siblings' digests
are; padrino carries it into the statement as it is.

## Rejected alternatives

**Kinds as an enumeration.** Rejected: each value would be one protocol's.

**The claim's content instead of a digest.** Rejected: padrino would carry blocks.

## Consequences

A slot -- a height and a round, a view -- joined the claim in 0.3.0 as an optional member, for the equivocation
query; a claim without one is written as in 0.2.0.

## Enforcement

The schema's `claim`; the statement in SPEC.md §6.

## Related

cartel's `P1-ADR-AChoiceIsOpaqueBytes`.
