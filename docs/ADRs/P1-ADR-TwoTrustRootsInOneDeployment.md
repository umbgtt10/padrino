# P1-ADR-TwoTrustRootsInOneDeployment

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

Trust starts somewhere. An operator runs a certificate authority whose root key certifies each member; a
permissionless or self-governing cluster has no operator, and each set vouches for the next. A deployment may want
both: the authority for who a node is, the chain for who is admitted ([`../DESIGN.md`](../DESIGN.md)).

## Decision

Every warrant -- what certifies an epoch's set or a credential -- names its **root**, a rule and its evidence:
- **`Authority`:** the evidence is checked against the authorities the instance trusts, each an id and its keys,
  trusted by `TrustAuthority`, the protocol's word;
- **`Chain`:** the evidence is checked against an epoch's members: for an epoch, the epoch before; for a credential,
  the epoch it is presented in -- a member vouching for a newcomer, the sponsor of padrino's name.

Both roots serve one instance, command by command. From 0.7.0 a claim, too, may be checked on the authorities' word
(`VerifyAuthorityClaim`): an operator's say on a change no epoch's members make -- a member removed, a key rotated --
where `VerifyClaim` checks a claim against an epoch's.

## Forcing constraints / Evidence

**One shape for both.** An authority is a signer outside the epochs: an id and its keys. Checking its signature is
checking a member's, against another set, so the evidence rows are the same rows.

**The first epoch may come from either.** A chain is founded by the protocol; an authority certifies an epoch with
none before it.

## Rejected alternatives

**The authority's key in the origin.** Rejected: trusting a key is a line of the log like any other, and a later
release that trusts a second authority, or stops trusting one, adds a command rather than an origin.

**Authorities as an epoch's members.** Rejected: an authority certifies epochs; it is not a member of one, and a
revocation of a member must not reach it.

## Consequences

- Revocations apply to members only: an authority's signature is never refused as revoked. Ceasing to trust an
  authority is a later command, when a protocol asks.
- Authority ids and member ids are separate namespaces.
- The record of an epoch or an admission keeps the root, the rule and the signers: on whose word.

## Enforcement

The vectors certify epochs and admit newcomers under each root, and both in one run.

## Related

[P1-ADR-EverySignerSetBelongsToAnEpoch](P1-ADR-EverySignerSetBelongsToAnEpoch.md),
[P1-ADR-AnAdmissionIsRecordedNotGranted](P1-ADR-AnAdmissionIsRecordedNotGranted.md).
