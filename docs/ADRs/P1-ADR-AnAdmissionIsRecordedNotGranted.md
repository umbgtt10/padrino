# P1-ADR-AnAdmissionIsRecordedNotGranted

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

A newcomer asking to join presents a credential: who it is, its keys, the epoch it is presented in, and a warrant --
an authority's signature, or a sponsor's among the epoch's members. Whether it then joins is the protocol's own
membership change; who asked, on whose word, and with what answer is the book a crash-tolerant protocol lacks today.

## Decision

`PresentCredential` checks the credential and records it with its answer, in the order presented:
- **admitted:** `NewcomerAdmitted`, its warrant's evidence holding;
- **refused:** `EvidenceFailed(failure)`, its evidence failing.

Both are records of the admissions book: the newcomer, the epoch, its keys, the root, the rule and the signers its
warrant named, and the answer. A command refused for its form or for the books -- an epoch not held, a newcomer
revoked or already a member -- is not a credential presented, and is not recorded.

An admission makes no one a member. A newcomer is a member of an epoch when a founded or certified set names it.

## Forcing constraints / Evidence

**"Each credential presented and its answer"** is one of the books the design settled ([`../DESIGN.md`](../DESIGN.md)).
A forged credential is evidence of an attack, and kept as such.

**Membership is the protocol's.** A crash-tolerant protocol commits a configuration change through its log; padrino
learns the set that results as the next epoch.

## Rejected alternatives

**An admission adding the newcomer to the epoch.** Rejected: an epoch, once held, never changes
([P1-ADR-EverySignerSetBelongsToAnEpoch](P1-ADR-EverySignerSetBelongsToAnEpoch.md)), and the protocol, not padrino,
decides who joins.

**Recording admitted credentials only.** Rejected: the refusals are the half an operator asks about.

## Consequences

The admissions book grows with every credential presented, a forged one included. No release sets a bound yet; a bound
on the book arrives as an optional construction parameter, its absence the unbounded book of 0.2.0, when a deployment
facing untrusted newcomers asks ([`../IMPLEMENTATION-PLAN.md`](../IMPLEMENTATION-PLAN.md) §4).

## Enforcement

The `newcomer-admitted` row and the failure rows under `PresentCredential`, each vector's final checkpoint holding
the admissions; the memory tier: a refused credential is the only refusal that holds memory.

## Related

[P1-ADR-TwoTrustRootsInOneDeployment](P1-ADR-TwoTrustRootsInOneDeployment.md).
