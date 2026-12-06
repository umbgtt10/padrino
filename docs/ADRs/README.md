# Architecture Decision Records

Each ADR documents one load-bearing property of `padrino` — succinct, self-contained, citable on its own. Priority
marks the dependency tier, not importance:

- **P0** — foundational axiom; padrino's identity rests on it.
- **P1** — derived or shape decision; follows from a P0.
- **P2** — structural; real, but below the core.

The ADRs say *why*; [`../DESIGN.md`](../DESIGN.md) says *how*: the purpose the owner settled, the vocabulary, the
commands and what is still open. [`../INVENTORY.md`](../INVENTORY.md) is what the protocols in view ask of
credentials, and [`P1-ADR-EverySliceOnlyAdds`](P1-ADR-EverySliceOnlyAdds.md) what keeps every release additive.

Two ADRs settle, for release 0.2.0, items the design left proposed or open, and say so in their status:
`P1-ADR-MembersAreNumbers` and `P1-ADR-ARevocationIsTheProtocolsWord`. They await the owner's review.

## Index

| ADR | Status | Property |
|---|---|---|
| [P0-ADR-CredentialsAreKeptOnClaimsAndEpochs](P0-ADR-CredentialsAreKeptOnClaimsAndEpochs.md) | Accepted | Any protocol: padrino knows claims, evidence, epochs' signer sets, rules and its books, and nothing else; one question serves all. |
| [P0-ADR-PadrinoVerifiesNeverSigns](P0-ADR-PadrinoVerifiesNeverSigns.md) | Accepted | Public keys only; no signature, share, key generation, membership decision, clock or storage. |
| [P0-ADR-CryptographyIsInjectedByCapability](P0-ADR-CryptographyIsInjectedByCapability.md) | Accepted | A trait per capability, injected through the one constructor; schemes are numbers the deployment chooses; evidence in one not injected is refused. |
| [P0-ADR-ARegistryNotAStateMachine](P0-ADR-ARegistryNotAStateMachine.md) | Accepted | Every output a function of the command, the records it reads and what the capabilities answer; no stage. |
| [P0-ADR-SpecificationIsNormativeCrateIsReference](P0-ADR-SpecificationIsNormativeCrateIsReference.md) | Accepted | Specified first and by hand in `spec/` -- schema, decision table, prose with the statements and the toy scheme, vectors; the crate is one implementation. |
| [P0-ADR-NoStdZeroUnsafe](P0-ADR-NoStdZeroUnsafe.md) | Accepted | `#![no_std]` with `alloc`, `#![forbid(unsafe_code)]`, BTree collections only. |
| [P1-ADR-OneEntryPointOneOutput](P1-ADR-OneEntryPointOneOutput.md) | Accepted | One `process(command)`, one output on a numbered receipt: what happened, `EvidenceFailed`, or `CommandRejected`. |
| [P1-ADR-TheLogIsTheRecord](P1-ADR-TheLogIsTheRecord.md) | Accepted | Every call logged as `(number, command, output)`; the books rebuilt by replay; the checkpoint a query; forgetting trusts less, never more. |
| [P1-ADR-EveryCallIsObserved](P1-ADR-EveryCallIsObserved.md) | Accepted | Every call reported once to an observer given at construction, which answers nothing. |
| [P1-ADR-IndependentModelOfTheSpecification](P1-ADR-IndependentModelOfTheSpecification.md) | Accepted | `padrino-spec-model`, a second implementation writing its own statements and its own toy scheme; vectors and random sequences checked against it. |
| [P1-ADR-NoLineTheSpecificationDoesNotAskFor](P1-ADR-NoLineTheSpecificationDoesNotAskFor.md) | Accepted | 100% coverage from the first function, under every tier and under the vectors alone. |
| [P1-ADR-VerifyAndRecordAreOneStep](P1-ADR-VerifyAndRecordAreOneStep.md) | Accepted | One synchronous, uninterrupted `no_std` call verifies and records; nothing reads a record half-made. |
| [P1-ADR-EverySignerSetBelongsToAnEpoch](P1-ADR-EverySignerSetBelongsToAnEpoch.md) | Accepted | Epochs consecutive and never changed: the first founded, each next one certified over the authorities or the epoch before. |
| [P1-ADR-TwoTrustRootsInOneDeployment](P1-ADR-TwoTrustRootsInOneDeployment.md) | Accepted | A warrant's root is the trusted authorities or the chain of epochs; both serve one instance. |
| [P1-ADR-AClaimIsAKindAndADigest](P1-ADR-AClaimIsAKindAndADigest.md) | Accepted | A u64 kind the protocol chooses and opaque digest bytes, never interpreted; padrino does not hash. |
| [P1-ADR-SignaturesCoverPadrinosStatements](P1-ADR-SignaturesCoverPadrinosStatements.md) | Accepted | Every signature covers padrino's statement: `padrino`, a tag, fixed-width fields in canonical order. |
| [P1-ADR-EvidenceHoldsWhollyOrNotAtAll](P1-ADR-EvidenceHoldsWhollyOrNotAtAll.md) | Accepted | Every signature genuine, or the evidence fails naming the first fault, the lowest at fault; then the rule decides. |
| [P1-ADR-BatchesAnswerAsSingles](P1-ADR-BatchesAnswerAsSingles.md) | Accepted | A batch answers each signature as a single check would; used when injected; the answer the same either way. |
| [P1-ADR-AnAdmissionIsRecordedNotGranted](P1-ADR-AnAdmissionIsRecordedNotGranted.md) | Accepted | Each credential presented is recorded with its answer, admitted or refused; membership is an epoch's. |
| [P1-ADR-ARevocationIsTheProtocolsWord](P1-ADR-ARevocationIsTheProtocolsWord.md) | Accepted, for review | In 0.2.0 a revocation is the protocol's word, permanent and in every epoch; a warrant later, optional. |
| [P1-ADR-MembersAreNumbers](P1-ADR-MembersAreNumbers.md) | Accepted, for review | Member and authority ids are u64 in 0.2.0: a statement must write them, which a value marker cannot. |
| [P1-ADR-ConformanceOnAToyScheme](P1-ADR-ConformanceOnAToyScheme.md) | Accepted | The vectors run on a toy scheme any implementation can write; a real adapter, and its known-answer tests, are its implementer's. |
| [P1-ADR-TheEvidenceShapesAreLeftOpen](P1-ADR-TheEvidenceShapesAreLeftOpen.md) | Accepted | Aggregates, thresholds, shares, rules and a group key, added in 0.3.0 to 0.5.0; five guards keep every 0.2.0 answer and vector valid. |
| [P1-ADR-EverySliceOnlyAdds](P1-ADR-EverySliceOnlyAdds.md) | Accepted | Every release only adds -- six rules -- and each slice follows one routine, the specification first; from the retired implementation plan. |
| [P2-ADR-TestingLadder](P2-ADR-TestingLadder.md) | Accepted | Seven tiers -- unit, conformance, exhaustive matrix, property, cluster simulation, replay, memory. |
| [P2-ADR-WorkspaceLaidOutByRole](P2-ADR-WorkspaceLaidOutByRole.md) | Accepted | `spec/`, `crates/`, `validation/`, `xtask/`, as the siblings. |

## Shared with the sibling bookkeepers

`faction`, `beggar` and `cartel` hold most of their principles in common, each under its own ADR; padrino holds them
too.

| Principle | faction | beggar | cartel | padrino |
|---|---|---|---|---|
| `no_std` + `alloc`, zero `unsafe` | [P0-ADR-NoStdZeroUnsafe](https://github.com/umbgtt10/faction/blob/main/docs/ADRs/P0-ADR-NoStdZeroUnsafe.md) | [P0-ADR-NoStdZeroUnsafe](https://github.com/umbgtt10/beggar/blob/main/docs/ADRs/P0-ADR-NoStdZeroUnsafe.md) | [P0-ADR-NoStdZeroUnsafe](https://github.com/umbgtt10/cartel/blob/main/docs/ADRs/P0-ADR-NoStdZeroUnsafe.md) | [P0-ADR-NoStdZeroUnsafe](P0-ADR-NoStdZeroUnsafe.md) |
| Protocol-independent | [P0-ADR-ProtocolAgnostic](https://github.com/umbgtt10/faction/blob/main/docs/ADRs/P0-ADR-ProtocolAgnostic.md) | [P0-ADR-ARecoveryIsACollectionOfChunks](https://github.com/umbgtt10/beggar/blob/main/docs/ADRs/P0-ADR-ARecoveryIsACollectionOfChunks.md) | [P0-ADR-ConsensusIsKeptOnBallots](https://github.com/umbgtt10/cartel/blob/main/docs/ADRs/P0-ADR-ConsensusIsKeptOnBallots.md) | [P0-ADR-CredentialsAreKeptOnClaimsAndEpochs](P0-ADR-CredentialsAreKeptOnClaimsAndEpochs.md) |
| Decides nothing; the caller acts | [P0-ADR-PureMealyNoIO](https://github.com/umbgtt10/faction/blob/main/docs/ADRs/P0-ADR-PureMealyNoIO.md) | [P0-ADR-AccountsNeverDecides](https://github.com/umbgtt10/beggar/blob/main/docs/ADRs/P0-ADR-AccountsNeverDecides.md) | [P0-ADR-CartelCountsNeverDecides](https://github.com/umbgtt10/cartel/blob/main/docs/ADRs/P0-ADR-CartelCountsNeverDecides.md) | [P0-ADR-PadrinoVerifiesNeverSigns](P0-ADR-PadrinoVerifiesNeverSigns.md) |
| A state machine, or a registry | [P0-ADR-PureMealyNoIO](https://github.com/umbgtt10/faction/blob/main/docs/ADRs/P0-ADR-PureMealyNoIO.md) | [P0-ADR-ARegistryNotAStateMachine](https://github.com/umbgtt10/beggar/blob/main/docs/ADRs/P0-ADR-ARegistryNotAStateMachine.md) | [P0-ADR-ARegistryNotAStateMachine](https://github.com/umbgtt10/cartel/blob/main/docs/ADRs/P0-ADR-ARegistryNotAStateMachine.md) | [P0-ADR-ARegistryNotAStateMachine](P0-ADR-ARegistryNotAStateMachine.md) |
| The specification is normative, the crate a reference | [P0-ADR-SpecificationIsNormativeCrateIsReference](https://github.com/umbgtt10/faction/blob/main/docs/ADRs/P0-ADR-SpecificationIsNormativeCrateIsReference.md) | [P0-ADR-SpecificationIsNormativeCrateIsReference](https://github.com/umbgtt10/beggar/blob/main/docs/ADRs/P0-ADR-SpecificationIsNormativeCrateIsReference.md) | [P0-ADR-SpecificationIsNormativeCrateIsReference](https://github.com/umbgtt10/cartel/blob/main/docs/ADRs/P0-ADR-SpecificationIsNormativeCrateIsReference.md) | [P0-ADR-SpecificationIsNormativeCrateIsReference](P0-ADR-SpecificationIsNormativeCrateIsReference.md) |
| One entry point | [P1-ADR-SingleEntryPoint](https://github.com/umbgtt10/faction/blob/main/docs/ADRs/P1-ADR-SingleEntryPoint.md) | [P1-ADR-OneEntryPointOneOutput](https://github.com/umbgtt10/beggar/blob/main/docs/ADRs/P1-ADR-OneEntryPointOneOutput.md) | [P1-ADR-OneEntryPointOneOutput](https://github.com/umbgtt10/cartel/blob/main/docs/ADRs/P1-ADR-OneEntryPointOneOutput.md) | [P1-ADR-OneEntryPointOneOutput](P1-ADR-OneEntryPointOneOutput.md) |
| Every call observed | [P2-ADR-TotalObservability](https://github.com/umbgtt10/faction/blob/main/docs/ADRs/P2-ADR-TotalObservability.md) | [P1-ADR-EveryCallIsObserved](https://github.com/umbgtt10/beggar/blob/main/docs/ADRs/P1-ADR-EveryCallIsObserved.md) | [P1-ADR-EveryCallIsObserved](https://github.com/umbgtt10/cartel/blob/main/docs/ADRs/P1-ADR-EveryCallIsObserved.md) | [P1-ADR-EveryCallIsObserved](P1-ADR-EveryCallIsObserved.md) |
| Replayable from its log | [P0-ADR-DeterministicReplayable](https://github.com/umbgtt10/faction/blob/main/docs/ADRs/P0-ADR-DeterministicReplayable.md) | [P1-ADR-TheLogIsTheRecord](https://github.com/umbgtt10/beggar/blob/main/docs/ADRs/P1-ADR-TheLogIsTheRecord.md) | [P1-ADR-TheLogIsTheRecord](https://github.com/umbgtt10/cartel/blob/main/docs/ADRs/P1-ADR-TheLogIsTheRecord.md) | [P1-ADR-TheLogIsTheRecord](P1-ADR-TheLogIsTheRecord.md) |
| Nothing stored durably | [P1-ADR-StatefulPersistencyFree](https://github.com/umbgtt10/faction/blob/main/docs/ADRs/P1-ADR-StatefulPersistencyFree.md) | [P1-ADR-TheLogIsTheRecord](https://github.com/umbgtt10/beggar/blob/main/docs/ADRs/P1-ADR-TheLogIsTheRecord.md) | [P1-ADR-TheLogIsTheRecord](https://github.com/umbgtt10/cartel/blob/main/docs/ADRs/P1-ADR-TheLogIsTheRecord.md) | [P1-ADR-TheLogIsTheRecord](P1-ADR-TheLogIsTheRecord.md) |
| An independent model of the specification | [P1-ADR-IndependentModelOfTheSpecification](https://github.com/umbgtt10/faction/blob/main/docs/ADRs/P1-ADR-IndependentModelOfTheSpecification.md) | [P1-ADR-IndependentModelOfTheSpecification](https://github.com/umbgtt10/beggar/blob/main/docs/ADRs/P1-ADR-IndependentModelOfTheSpecification.md) | [P1-ADR-IndependentModelOfTheSpecification](https://github.com/umbgtt10/cartel/blob/main/docs/ADRs/P1-ADR-IndependentModelOfTheSpecification.md) | [P1-ADR-IndependentModelOfTheSpecification](P1-ADR-IndependentModelOfTheSpecification.md) |
| No line the specification does not ask for | [P1-ADR-NoLineTheSpecificationDoesNotAskFor](https://github.com/umbgtt10/faction/blob/main/docs/ADRs/P1-ADR-NoLineTheSpecificationDoesNotAskFor.md) | [P1-ADR-NoLineTheSpecificationDoesNotAskFor](https://github.com/umbgtt10/beggar/blob/main/docs/ADRs/P1-ADR-NoLineTheSpecificationDoesNotAskFor.md) | [P1-ADR-NoLineTheSpecificationDoesNotAskFor](https://github.com/umbgtt10/cartel/blob/main/docs/ADRs/P1-ADR-NoLineTheSpecificationDoesNotAskFor.md) | [P1-ADR-NoLineTheSpecificationDoesNotAskFor](P1-ADR-NoLineTheSpecificationDoesNotAskFor.md) |
| The testing ladder | [P2-ADR-TestingLadder](https://github.com/umbgtt10/faction/blob/main/docs/ADRs/P2-ADR-TestingLadder.md) | [P2-ADR-TestingLadder](https://github.com/umbgtt10/beggar/blob/main/docs/ADRs/P2-ADR-TestingLadder.md) | [P2-ADR-TestingLadder](https://github.com/umbgtt10/cartel/blob/main/docs/ADRs/P2-ADR-TestingLadder.md) | [P2-ADR-TestingLadder](P2-ADR-TestingLadder.md) |
| The workspace laid out by role | [P2-ADR-WorkspaceLaidOutByRole](https://github.com/umbgtt10/faction/blob/main/docs/ADRs/P2-ADR-WorkspaceLaidOutByRole.md) | [P2-ADR-WorkspaceLaidOutByRole](https://github.com/umbgtt10/beggar/blob/main/docs/ADRs/P2-ADR-WorkspaceLaidOutByRole.md) | [P2-ADR-WorkspaceLaidOutByRole](https://github.com/umbgtt10/cartel/blob/main/docs/ADRs/P2-ADR-WorkspaceLaidOutByRole.md) | [P2-ADR-WorkspaceLaidOutByRole](P2-ADR-WorkspaceLaidOutByRole.md) |

## Template

```markdown
# <Priority>-ADR-<Name>

- **Status:** Accepted | Proposed | Superseded by <ADR>
- **Date:** YYYY-MM-DD
- **Priority:** P0 (axiom) · P1 (derived) · P2 (structural)

## Context
The forces and tension this resolves.

## Decision
The choice, in one quotable sentence.

## Forcing constraints / Evidence
Why this was forced, not freely chosen — the real evidence. `N/A` if none.

## Rejected alternatives
What we did not do, and why.

## Consequences
What it commits us to; what it costs; obligations pushed onto consumers.

## Enforcement
The specific test, gate, or structural mechanism that keeps it true.

## Related
Links to other ADRs (same or sibling repos) and architecture docs.
```

Fields that do not apply are marked `N/A` rather than padded. Each ADR is a snapshot of the decision as it stands
today, not a changelog.
