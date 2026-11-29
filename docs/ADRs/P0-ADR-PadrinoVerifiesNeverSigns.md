# P0-ADR-PadrinoVerifiesNeverSigns

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P0 (axiom)

## Context

Credentials need two kinds of work:
- **signing:** producing a signature or a share, with a secret key;
- **verifying:** checking a signature against a public key, and keeping the books on who is trusted.

Kept in one crate, the verifying inherits everything the signing needs: secret keys in memory, their storage, a
secure element, a source of randomness. And a bookkeeper that signs can be asked to sign what it should not.

## Decision

padrino verifies and never signs. It holds public keys only, and decides nothing beyond whether a claim holds:
- no signature or share produced;
- no key generation run;
- no membership decided: an admission is recorded, never granted
  ([P1-ADR-AnAdmissionIsRecordedNotGranted](P1-ADR-AnAdmissionIsRecordedNotGranted.md));
- no consequence of a fault chosen: a signer caught equivocating is reported, never judged;
- no clock, no storage, no randomness.

## Forcing constraints / Evidence

**Keys stay where they belong:** with the node, or in a board's secure element. A bookkeeper that never sees a
secret key cannot leak one.

**Combining shares needs public material only** ([`../DESIGN.md`](../DESIGN.md), where its edges are), so even the
0.4.0 work of combining verified shares into the signature they make signs nothing.

**Determinism needs no clock and no randomness.** A batch verifier that randomises internally is the adapter's
business; what padrino answers is the same either way
([P1-ADR-BatchesAnswerAsSingles](P1-ADR-BatchesAnswerAsSingles.md)).

## Rejected alternatives

**A signing capability beside the verifying ones.** Rejected: the secret key would reach the crate, and the crate's
conformance would need one.

**padrino deciding admissions.** Rejected: who joins is the protocol's, through its own membership change; padrino
says on whose word a newcomer came, and whether that word holds.

## Consequences

Three layers, as for every bookkeeper:
1. padrino verifies and keeps the books.
2. Each protocol's integration point translates.
3. The protocol decides, and signs with its own keys.

The dependency runs one way: a protocol depends on padrino, never the reverse.

## Enforcement

No capability trait has a method that takes a secret key; the one that returns a signature,
`ThresholdSignatures::combine`, makes it from shares already verified. The crate's manifest has no
dependency; the cryptography arrives through the capabilities injected
([P0-ADR-CryptographyIsInjectedByCapability](P0-ADR-CryptographyIsInjectedByCapability.md)).

## Related

cartel's `P0-ADR-CartelCountsNeverDecides`, beggar's `P0-ADR-AccountsNeverDecides`.
