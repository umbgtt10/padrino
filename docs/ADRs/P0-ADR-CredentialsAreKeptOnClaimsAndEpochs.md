# P0-ADR-CredentialsAreKeptOnClaimsAndEpochs

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P0 (axiom)

## Context

Four protocols are padrino's targets ([`../DESIGN.md`](../DESIGN.md)): a crash-tolerant protocol first, then IBFT,
HotStuff and HoneyBadger BFT. Each asks something of credentials in its own words: who may join and on whose word;
every message's signature; a certificate of a quorum; a coin's shares. A bookkeeper that speaks one protocol's words
serves that protocol only, and is written again by the next.

## Decision

padrino knows claims, evidence, signer sets in epochs, rules and the books of epochs, admissions, revocations, verified
claims and transcripts, and nothing else. One question serves every protocol: **does this claim hold, given this
evidence, checked against this epoch's signers, by this rule?**

- A claim is a kind and a digest and, from 0.3.0, optionally a slot; the kind is a tag the protocol chooses and padrino
  never interprets ([P1-ADR-AClaimIsAKindAndADigest](P1-ADR-AClaimIsAKindAndADigest.md)).
- Evidence is signatures, each tagged with its scheme, in one of the shapes the specification names.
- A signer set is an epoch's ([P1-ADR-EverySignerSetBelongsToAnEpoch](P1-ADR-EverySignerSetBelongsToAnEpoch.md)), or
  the authorities the instance trusts ([P1-ADR-TwoTrustRootsInOneDeployment](P1-ADR-TwoTrustRootsInOneDeployment.md)).
- A rule is the protocol's, a value in the command: any member in 0.2.0; at least k distinct signers and one named
  signer from 0.3.0.

## Forcing constraints / Evidence

| protocol | asks | padrino hears |
|---|---|---|
| crash-tolerant | may this server join, on whose word? | a credential: a newcomer, its keys, an epoch, and a warrant |
| crash-tolerant | is this the key behind that transport? | an epoch's record, or a claim checked against it |
| IBFT | does this commit seal hold? | a claim: a kind and a digest, evidence, a rule over an epoch |
| IBFT | is the next validator set the one the last one signed? | an epoch certified by a rule over the epoch before |
| HotStuff | does this quorum certificate hold? | the same claim, its evidence an aggregate or a threshold signature |
| HoneyBadger BFT | is this coin share genuine? | the same claim, its shares combined by `CombineShares` |

The question is the same in every row; only the evidence's shape and the rule differ, and both are values.

## Rejected alternatives

**A protocol's words in the types:** height, view, validator, commit seal, quorum certificate. Rejected: each is one
protocol's, and the next protocol would read them wrongly.

**A verifier per protocol.** Rejected: the checking is the same; only the protocol's translation differs, and that
is the integration point's.

## Consequences

The vocabulary is padrino's own ([`../DESIGN.md`](../DESIGN.md), the vocabulary). Each protocol reaches padrino through
one integration point, the only place its words meet padrino's. A protocol that needs a shape of evidence or a rule
padrino does not have yet gets it as an addition, never a change
([P1-ADR-TheEvidenceShapesAreLeftOpen](P1-ADR-TheEvidenceShapesAreLeftOpen.md)).

## Enforcement

The conformance tier's vocabulary test: no word the vocabulary leaves out is among the schema's names or the crate's
public ones.

## Related

cartel's `P0-ADR-ConsensusIsKeptOnBallots`, faction's `P0-ADR-ProtocolAgnostic`, beggar's
`P0-ADR-ARecoveryIsACollectionOfChunks`.
