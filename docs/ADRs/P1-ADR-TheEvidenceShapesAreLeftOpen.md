# P1-ADR-TheEvidenceShapesAreLeftOpen

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

The specification covers four targets from the start and the code grows as each needs it
([`../DESIGN.md`](../DESIGN.md)): 0.2.0 checks individual signatures by one rule; later releases add two shapes of
evidence, two rules, a group key, a verified-claims book and capabilities. If 0.2.0's shapes had to change for them,
every log and vector of 0.2.0 would be lost.

## Decision

Five guards keep the door open:
1. **Evidence, rule and root are each their own enumeration,** with one, one and two values in 0.2.0:
   `Individual`; `AnyMember`; `Authority` and `Chain`. Later values are added, never changed.
2. **The specification's JSON only grows.** A member a later version adds is omitted wherever it holds the value
   that keeps the earlier behaviour.
3. **Statements only grow,** a later field written after the earlier ones and only when given.
4. **Released vectors are kept.** `spec/released.json` lists each by id, the version that released it and the SHA-256
   of its bytes. A released vector is never edited; one a later version finds defective is withdrawn openly, as
   faction's are: marked at that version, its bytes moved unchanged to `spec/withdrawn/`.
5. **A row is added to an existing command only for a situation its own addition creates.**

## Forcing constraints / Evidence

| release | adds | the shapes it needs |
|---|---|---|
| 0.3.0, IBFT | rules `AtLeast { signers }` and `Named { signer }`, their failures; a claim's optional slot; a verified-claims book with an optional retention; an equivocation query | new values of `Rule`, an optional claim member, an optional checkpoint member, a command |
| 0.4.0, HotStuff | evidence `Aggregate` and `Threshold`, shares checked and combined; an epoch's optional group key; capabilities for each | new values of `Evidence`, an optional set member, commands |
| 0.5.0, HoneyBadger BFT | key-generation transcripts, a group key held for the next epoch; decryption shares checked; the common coin as a threshold signature over a claim | commands, new rejections, failures and outputs, an optional checkpoint member, capabilities |
| 0.6.0, Raft | an admissions bound, the oldest admission forgotten past it | an optional origin member, an optional checkpoint member |

None changes an answer 0.2.0 gives.

## Rejected alternatives

**Building them all in 0.2.0.** Rejected: nothing asked for them yet; each came with the release whose protocol asks.

## Consequences

Each arrived as an addition; every vector of 0.2.0 passes unchanged under 0.5.0. What no release has built yet, the
specification lists in its "not yet" section.

## Enforcement

The conformance tier: every released vector present and unchanged by digest, and passing.

## Related

cartel's `P1-ADR-TheQuorumShapeIsLeftOpen`; faction's withdrawn vectors.
