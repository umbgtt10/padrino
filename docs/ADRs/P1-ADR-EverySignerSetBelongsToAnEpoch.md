# P1-ADR-EverySignerSetBelongsToAnEpoch

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

Signer sets change: a server joins, a validator set changes at a stated height, a reconfiguration, a fresh key
generation. A claim checked against "the members" is ambiguous the moment they change.

## Decision

Every signer set belongs to an epoch, a number. An epoch's record is its set -- each member and its keys, at most one
key a scheme -- and how it was established:
- **founded:** the first epoch of a chain, given by the protocol (`FoundEpoch`), once, while the books hold none;
- **certified:** the next epoch, `CertifyEpoch`, its set a statement whose evidence holds by a rule over the
  authorities or over the epoch before ([P1-ADR-TwoTrustRootsInOneDeployment](P1-ADR-TwoTrustRootsInOneDeployment.md)).

Epochs are consecutive: each certified epoch is one more than the latest. From 0.7.0, an instance given ascending
epochs at its origin holds them ascending instead: each certified epoch above the latest, at any distance, the epoch
before it the latest held -- for a protocol that numbers its sets as it runs, IBFT's by the height each is in force
from. An epoch, once held, never changes. A claim names the epoch it is checked against.

## Forcing constraints / Evidence

**The next epoch's set is a claim like any other** ([`../DESIGN.md`](../DESIGN.md)): certified by evidence, checked by a
rule, against a signer set -- the epoch before's. One shape serves a validator set changed at a height, a
reconfiguration, the output of a key generation (from 0.5.0) and a member vouching for the next set.

**Consecutive epochs make the chain unbroken:** every epoch but the first is certified by the one before, so a
fresh instance that is shown the founding and every certification in order holds exactly the sets the cluster holds.

## Rejected alternatives

**Mutable sets.** Rejected: a claim verified yesterday would answer differently today for no reason the log shows.

**Gaps between epochs.** Rejected as the rule: the epoch "before" would be ambiguous. Taken from 0.7.0 as an instance's
choice, the ambiguity answered: the epoch before is the latest held, which for consecutive epochs it already is, and an
instance not given ascending epochs refuses a gap as before.

## Consequences

- A revocation does not edit an epoch's record; it is a book of its own, read beside it
  ([P1-ADR-ARevocationIsTheProtocolsWord](P1-ADR-ARevocationIsTheProtocolsWord.md)).
- At the top of u64 no epoch follows: a certification there is refused as not the next epoch, naming the latest --
  under ascending epochs, as not above it.
- From 0.7.0, under an epochs bound, the oldest epoch is forgotten as the next is held, the latest never: a claim in
  an epoch forgotten is answered as in one never held.
- From 0.4.0 an epoch's record may hold a group key, bound into its set's statement; from 0.5.0 a transcript may
  supply it.

## Enforcement

The rows `already-founded`, `epoch-not-next`, from 0.7.0 `epoch-not-above`, `no-preceding-epoch` and
`epoch-not-held`; the cluster simulation's
agreement invariant: no two nodes hold different sets for one epoch.

## Related

[P1-ADR-SignaturesCoverPadrinosStatements](P1-ADR-SignaturesCoverPadrinosStatements.md).
