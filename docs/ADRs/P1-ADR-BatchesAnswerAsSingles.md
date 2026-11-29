# P1-ADR-BatchesAnswerAsSingles

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

Verifying many signatures at once is cheaper than one by one for some schemes -- Ed25519's batch equation, an
accelerator's queue -- and more expensive to get right: a batch that fails says only that something in it is wrong.

## Decision

A `SignatureBatches` capability answers, for every signature in a batch, what `SingleSignatures` would answer for it
alone. padrino checks the signatures of one scheme in a piece of evidence as one batch when a batch capability for
that scheme is injected, and one by one otherwise. A scheme is injected for individual signatures when either
capability is. The answer is the
same however the adapter checks them.

## Forcing constraints / Evidence

**The answer names the lowest signer whose signature is invalid**
([P1-ADR-EvidenceHoldsWhollyOrNotAtAll](P1-ADR-EvidenceHoldsWhollyOrNotAtAll.md)), so a batch must answer signature by
signature. An adapter whose batch equation fails falls back to checking each.

**Determinism.** A batch verifier that draws its own randomness is the adapter's business; its answers per signature
are still the singles' answers.

## Rejected alternatives

**A batch answering one `bool`.** Rejected: padrino could not name the fault.

**padrino choosing by size.** Rejected: when batching pays is the adapter's knowledge, not padrino's.

## Consequences

The conformance tier runs every vector twice: with the toy scheme for every shape without batches, and with
batches as well, and both must answer alike. An implementer whose adapter offers both checks them alike on
its scheme's known answers and on forgeries.

## Enforcement

The conformance tier's two runs; the coverage gate over the vectors alone reaches both paths.

## Related

[P0-ADR-CryptographyIsInjectedByCapability](P0-ADR-CryptographyIsInjectedByCapability.md).
