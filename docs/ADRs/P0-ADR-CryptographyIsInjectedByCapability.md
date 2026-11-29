# P0-ADR-CryptographyIsInjectedByCapability

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P0 (axiom)
- **Amended:** 2026-11-29 -- padrino ships no adapter: the cryptography a deployment injects is its implementer's choice
  (the owner's word).

## Context

Signature schemes differ in everything a verifier would have to know: Ed25519, BLS aggregates, threshold schemes,
post-quantum schemes. A board affords some and not others, and which it affords is measured, not assumed
([`../DESIGN.md`](../DESIGN.md)). The three other bookkeepers are generic over values they never interpret; padrino
cannot be: whether a signature verifies is behaviour.

## Decision

padrino names no scheme. Cryptography reaches it through capability traits, each a trait of its own, injected
through the one constructor:
- in 0.2.0, **single signatures** (`SingleSignatures`) and **batches** of them (`SignatureBatches`);
- from 0.4.0, **aggregates** (`AggregateSignatures`) and **threshold signatures** (`ThresholdSignatures`), shares
  checked and combined;
- from 0.5.0, **key generations** (`KeyGenerations`) and **decryption shares** (`DecryptionShares`).

A key and a signature are opaque bytes tagged with a **scheme**, a number padrino never interprets. An adapter says
which scheme it verifies; the deployment chooses the number. Evidence in a scheme no injected capability verifies is
refused, never guessed at: `EvidenceFailed(SchemeNotInjected)`.

## Forcing constraints / Evidence

**The scheme is the deployment's choice, not padrino's.** An adapter is constructed with the scheme number it
answers for, so two deployments may number the same scheme differently, and padrino never needs to know which
scheme a number is.

**A capability per trait lets a deployment inject only what it affords.** A microcontroller injects single
signatures; a server adds batches; a HotStuff deployment adds aggregates. Nothing a deployment did not inject
is reachable.

**Verifying is synchronous.** Each capability answers in the call, so verifying and recording stay one step
([P1-ADR-VerifyAndRecordAreOneStep](P1-ADR-VerifyAndRecordAreOneStep.md)).

## Rejected alternatives

**A scheme wired in**, Ed25519 in the crate. Rejected: the crate would carry one scheme's dependencies everywhere,
and a board without it could not use padrino.

**One trait with every capability**, defaulted methods for those a scheme lacks. Rejected: a default would guess,
and traits declare without implementing.

**Schemes named by an enumeration in padrino.** Rejected: a new scheme would be a change to padrino.

**Evidence in an unknown scheme accepted, or skipped.** Rejected: unverified is not verified.

## Consequences

padrino is the first bookkeeper with a behavioural dependency, so its conformance needs a scheme. The
specification defines a toy scheme every implementation can write in a few lines
([P1-ADR-ConformanceOnAToyScheme](P1-ADR-ConformanceOnAToyScheme.md)). padrino ships the capability traits and no
adapter: which cryptography a deployment injects -- the scheme, the crate it comes from, its licence, whether it
batches -- is its implementer's choice, and so is testing it against the scheme's published known answers, such as
RFC 8032's for Ed25519.

A capability answers for its scheme only; given two for one scheme, padrino uses the first.

## Enforcement

- The crate's manifest has no dependency.
- The capability traits declare and do not implement.
- The vectors' `scheme-not-injected` row.

## Related

[P0-ADR-PadrinoVerifiesNeverSigns](P0-ADR-PadrinoVerifiesNeverSigns.md),
[P1-ADR-BatchesAnswerAsSingles](P1-ADR-BatchesAnswerAsSingles.md).
