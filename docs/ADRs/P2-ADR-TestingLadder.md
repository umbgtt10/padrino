# P2-ADR-TestingLadder

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P2 (structural)

## Context

One style of test catches one class of failure. The vectors prove the specification's samples; a property test
explores sequences nobody wrote; neither drives several nodes' books through a cluster where certifications are lost,
duplicated, reordered or forged.

## Decision

padrino's correctness rests on the siblings' ladder of seven tiers, all run by the gates:

| tier | proves | catches |
|---|---|---|
| 1. unit | each type alone, one test file per source file, the crate's and the model's | a type wrong in isolation |
| 2. conformance | every vector against the model and the crate, under single signatures and under batches, valid against the schema, every row exercised, every released vector unchanged | a departure from the specification |
| 3. exhaustive matrix | every command in every situation over small sets, keys and evidence, against the model | a situation no vector names |
| 4. property | the crate against the model over random sequences; receipts one more each call; no epoch ever changes; no claim held on a revoked or unknown signer; a refusal changes nothing, a refused credential only the admissions; no more admissions than their bound, every answer alike under it | a sequence nobody wrote down |
| 5. cluster simulation | several nodes fed one chain of certifications, honest and forged, lost, duplicated and reordered, nodes restarting fresh; checked by agreement -- no two nodes hold different sets for one epoch -- and by no forged set ever held | what happens between nodes, and across a crash |
| 6. replay | logs replayed into a fresh instance: every receipt rebuilt, a dropped line found | a log that cannot rebuild the books |
| 7. memory | a counting allocator: the books holding what their records need, nothing for a query or a refused command, no more claims or admissions than their bounds, nothing left after a drop | growth no other tier sees |

## Rejected alternatives

**The vectors alone.** Rejected: they are samples.

**A system tier.** Not applicable: padrino has no transport; its system tier is its consumers'.

## Consequences

A command lands in every tier that applies to it, in the slice that brings it. Tier 5 is seeded, so a failure
replays.

## Enforcement

Stage 1 runs every tier; stage 2's coverage gate measures every tier together and the conformance tier alone.

## Related

beggar's, faction's and cartel's ADRs of the same name.
