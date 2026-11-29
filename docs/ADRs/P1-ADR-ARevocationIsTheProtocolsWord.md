# P1-ADR-ARevocationIsTheProtocolsWord

- **Status:** Accepted -- settled for 0.2.0, for the owner's review
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

A member removed, a key compromised, a server back under a new identity: padrino must stop trusting a member's
signatures. Who says so differs: a crash-tolerant protocol removes a member through its log; an operator revokes a
certificate.

## Decision

In 0.2.0, `RevokeMember { member }` is the protocol's word, carrying no evidence, as `FoundEpoch` and
`TrustAuthority` are. A revocation is permanent and reaches every epoch:
- evidence signed by a revoked member fails, `SignerRevoked`, whatever epoch it is checked against;
- a set that names a revoked member is refused, `RevokedMember`, and so is a credential whose newcomer is revoked;
- revoking a member twice is refused, `AlreadyRevoked`.

Any id may be revoked, a member of an epoch or not.

## Forcing constraints / Evidence

**The first consumer decides removal through its log.** Its committed removal is the word padrino records.

**Permanent and everywhere is the safe reading** of a compromised key: a signature it made before the revocation is
no more trustworthy than one after. A server that lost its storage comes back under a new id.

## Rejected alternatives

**A revocation warranted by the authority or the chain, in 0.2.0.** Deferred: it arrives as an optional warrant on
`RevokeMember`, its absence the protocol's word, when a protocol without a log of its own asks.

**Revoking a key rather than a member.** Deferred: a member's keys change with its next epoch.

## Consequences

Epoch records are never edited by a revocation; the revocations are a book of their own, in the checkpoint as the
members revoked, in ascending order.

## Enforcement

The rows `already-revoked`, `member-revoked`, `revoked-member` and `signer-revoked`.

## Related

[P1-ADR-EverySignerSetBelongsToAnEpoch](P1-ADR-EverySignerSetBelongsToAnEpoch.md).
