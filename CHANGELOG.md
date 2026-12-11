# Changelog

The crate's versions. The specification in [`spec/`](spec/SPEC.md) is versioned on its own; each release names the
version it conforms to. The first release with an API is 0.2.0: 0.1.0 on crates.io is the name's placeholder.

## [Unreleased]

## [0.7.0] — 2026-12-11

### Published on crates.io

Slice 6, epochs a protocol numbers as it runs, for IBFT's keys by certificate, released at the owner's word of
2026-12-11. Conforms to the specification's version 0.7.0: every vector of 0.2.0 to 0.6.0 is answered alike, and 32
are added and released, 244 in all. Every addition is optional, its absence keeping 0.6's behaviour; the types gain
fields and a command, so a consumer names them once.

#### Added
- Ascending epochs, `Fresh::ascending_epochs`: each certified epoch above the latest at any distance, the epoch before
  it the latest held; `Rejection::NotAboveTheLatest { latest }`, the row `epoch-not-above`, for a certification and a
  transcript; a transcript held for an epoch below one certified is no longer held. `Books::ascends`.
- An epochs bound, `Fresh::epochs_bound`: the most epochs held, the oldest forgotten as the next is held, the latest
  never -- a bound of 0 holds it alone.
- A claim on the authorities' word, `Command::VerifyAuthorityClaim { claim, rule, evidence }`, answered `ClaimHeld`
  or `EvidenceFailed`, the row `authority-claim-held`; not kept among the verified claims. `Clerk::verify_authority`.
- `Checkpoint::ascending_epochs` and `Checkpoint::epochs_bound`.
- The exhaustive matrix asks every command under ascending epochs and under an epochs bound, and the authorities'
  claim with authority 7's own evidence; random sequences run from three origins in turn and ask the authorities'
  claim; the memory tier holds a long chain under an epochs bound to what a short one holds.

#### Changed
- `Books::new` takes the two origin fields after the admissions bound, and `Fresh` and `Checkpoint` carry them:
  every construction names them, `false` and `None` keeping 0.6's behaviour.
- `P1-ADR-EverySignerSetBelongsToAnEpoch` and `P1-ADR-TwoTrustRootsInOneDeployment` amended; DESIGN.md settles 0.7.0.

## [0.6.2] — 2026-12-06

### Published on crates.io

A patch release. The books' space, for the boards: no B-tree left in padrino. Nothing an output says changes and
nothing public changes: conforms to the specification's version 0.6.0, its 212 vectors answered alike.

#### Changed
- The members revoked are a list, ascending, each revocation growing it by the one alone: eight bytes a member where
  a B-tree held a node of eleven -- three revoked hold 24 bytes where they held 104. A member revoked already is
  refused before the books, so a revocation inserts in its place with nothing to look for.
- The equivocation query gathers each signer's digests of the kind and slot as pairs, groups them by signer through
  the one sort of keys and places, and keeps each signer's digests ascending, each once -- where a map of sets held
  them. The repeats a form names, and the schemes a signature check gathers, are found by sorting, not by a set.
- Measured for the boards' target (`thumbv7em-none-eabihf`), the crate built as a dependency: 110,487 bytes to
  102,337 at the release profile's defaults (-7.4%), 74,363 to 62,319 at opt-level "s" (-16.2%); its B-tree code,
  15,444 bytes, gone. Through IBFT, a signed run's allocations 37,461 to 36,161, its bytes allocated -2.7%.

#### Added
- The books' test of one claim held twice by two sets of signers that share one: that signer is behind one digest,
  and no equivocation. The map of sets deduplicated it unasked; the list does so on purpose, and the test says so.
- The memory tier's members revoked, eight bytes each.

## [0.6.1] — 2026-12-06

### Published on crates.io

A patch release. The boards' flash: padrino 0.6.0 cost an STM32F767's image 102,576 bytes, about 60 KB of it the
standard library's stable sort, compiled once for each kind of entry padrino sorts (`etheram-ibft`'s open point,
2026-12-06). Built as a dependency for `thumbv7em-none-eabihf` at the release profile's defaults, the crate's code goes
from 148,155 bytes to 110,365 (-25.5%), and at opt-level "s" from 85,961 to 74,253. Nothing an output says changes and
nothing is ordered differently: conforms to the specification's version 0.6.0, its 212 vectors answered alike.

#### Changed
- Every sort goes through one: `rows::ascending::Ascending` sorts each entry's key with its place, unstably -- the
  place breaks every tie, so equal keys keep the order given, as a stable sort keeps them -- and either answers those
  places or moves the entries into them. A book's holders by id and their keys by scheme, a statement's members and
  keys, and a group's shares by signer share that one sort's code, where each compiled a stable sort of its own. A
  signature check gathers its schemes by inserting each, not by collecting them, which sorted them stably first.
- Measured for the boards' target (`thumbv7em-none-eabihf`, the release profile's defaults): the crate's code
  152,864 bytes to 116,461 (-23.8%), its sort code 58,902 to 17,864 and none of it a stable sort's. Through IBFT, a
  signed run's allocations 45,261 to 43,961: one fewer a signature check, the schemes no longer collected first.
- A held claim's record is made only for books that keep one: the open point "A claim is copied for books that keep
  none", closed. `Clerk::verify` asks `Books::retains` -- a retention above 0 -- before it copies the claim and its
  signers into a `VerifiedClaim`; books with no retention, or one of 0, kept nothing of it either way. Through IBFT, a
  signed run's allocations 43,961 to 41,361, two fewer a signature check. `Books::keep` no longer looks at the
  retention first: books with none keep at most none, as a retention of 0 does, and are never handed a claim.
- The implementation plan retired at the owner's word, every slice built: its additivity rules and each slice's
  routine are `P1-ADR-EverySliceOnlyAdds`; what waits until a protocol asks is the README's roadmap; the plan is in
  `docs/history/`, beside the open point closed above.

#### Added
- `Books::retains`, whether the books keep a held claim at all.
- `Ascending`'s tests: every order of five entries, two keys repeated, and two hundred entries over four keys, each
  ordered as the standard library's stable sort orders them.

## [0.6.0] — 2026-11-29

### Published on crates.io

Slice 5, an admissions bound, for a crash-tolerant protocol admitting self-joining servers by credential. Conforms to
the specification's version 0.6.0; its 6 new vectors are released beside the 206 of 0.2.0 to 0.5.0, which it answers
alike.

#### Added
- `Fresh::admissions_bound`, an `Option<u64>` beside the retention: the most admissions the instance keeps. Once the
  admissions number it, the oldest is forgotten as the next is recorded, so the book never holds more; a bound of 0
  keeps none; `None` keeps every admission, as before. A credential is answered and recorded as before, admitted or
  refused, and a rejected one forgets nothing: no new row, and no answer changes.
- `Checkpoint::admissions_bound`: the bound the instance was given, shown beside the admissions as the verified
  claims' book shows its retention.

#### Changed
- `Fresh` gains `admissions_bound` and `Checkpoint` gains `admissions_bound`: `None` keeps 0.5.0's behaviour, but a
  literal must name it.
- `Books::new` takes the admissions bound after the retention.

#### Validation
- Vectors 207 to 212: the bound reached, passed and 0; a refused forgery pushing out the oldest admission; a rejected
  credential forgetting nothing; a bound beside a retention, each keeping its own book.
- The matrix's situations each carry their origin, two of them bounding the admissions, at 1 and at 0; the generator
  leans one credential in two to a stranger's, genuine or forged; properties that a bounded instance holds no more
  admissions than its bound, the latest an unbounded one holds, and answers every call alike; the memory tier holds
  a flood of forged credentials at the bound, as it holds a flood of claims at the retention.

## [0.5.1] — 2026-11-29

### Published on crates.io

The README and the crate's front page, reviewed; nothing else changed. Conforms to the specification's version 0.5.0
and answers its 206 vectors alike.

#### Changed
- The opening line says `padrino` verifies, never signs, and holds no secrets; the status names each slice by the
  protocol it serves.
- "How it works" gains what each protocol calls, as intended: no protocol is integrated yet, and Raft's integration
  comes first.
- "Why padrino?" states what the gates measure in place of a claim that no path is untested: every line, region and
  function of the crate and of its model covered, by every tier and by the conformance vectors alone, and every row of
  the decision table exercised by a vector. The opening paragraph's "fully tested" gives way to every line covered by
  the specification's vectors.
- "Siblings" shows the four bookkeepers around the protocol, with a call the protocol makes to each.

## [0.5.0] — 2026-11-29

### Published on crates.io

Slice 4, shares, for HoneyBadger BFT, the last of the four. Conforms to the specification's version 0.5.0; its 19
new vectors are released beside the 187 of 0.2.0 to 0.4.0, which it answers alike.

#### Added
- `RecordTranscript { epoch, scheme, transcript }`, answered by `TranscriptRecorded { group_key }`: a key generation
  the latest epoch's members ran, for the next epoch, checked by the capability given their keys; its group key held
  until that epoch's certification takes it. Its rejection `TranscriptAlreadyRecorded` and its failure
  `TranscriptInvalid`.
- A certification bringing no group key takes the transcript's, written in its set's statement; one bringing another
  is refused, `GroupKeyContested`. The checkpoint shows the transcripts held.
- `CheckDecryptionShares { epoch, ciphertext, shares }`, answered by `DecryptionSharesChecked { signers }`: members'
  decryption shares of a ciphertext checked under their keys in the group key's scheme, at least its threshold of
  them. It changes nothing; `padrino` never decrypts.
- The common coin, as the specification states it: a threshold signature over a claim the protocol names, combined
  by `CombineShares`. No new command.
- The capabilities `KeyGenerations` and `DecryptionShares`; `Transcript`, `TranscriptRows`, `ShareRows::decrypted`,
  `BookRows::transcribing`, and `Verifier::first`, the one lookup for every kind of capability.

#### Changed
- `Capabilities` gains `generations` and `decryptions`, and `Checkpoint` gains `transcripts`: each empty keeps
  0.4.0's behaviour, but a literal must name it.
- `BookRows::certifying` takes the group key the certification brings.
- `Verifier::aggregate` and `Verifier::threshold` give way to `Verifier::first`, given the kind's capabilities, the
  scheme and the kind's `scheme`.

#### Validation
- The toy scheme gains key generations and decryption shares; the matrix asks both commands in every situation, one
  with a transcript recorded among them, and certifies bringing another key and signed with the transcript's; the
  generator draws transcripts, decryption shares and certifications that take a transcript's key; a property that a
  certified epoch holds the key it brings, or else its transcript's, which it takes.

## [0.4.0] — 2026-11-29

### Published on crates.io

Slice 3, aggregates, for HotStuff. Conforms to the specification's version 0.4.0; its 30 new vectors are released
beside the 157 of 0.2.0 and 0.3.0, which it answers alike.

#### Added
- The evidence `Aggregate { scheme, signers, signature }`, one signature over its signers' keys, and `Threshold {
  signature }`, under the group key of the epoch the set is, naming no signer; their failures `AggregateInvalid`,
  `NoGroupKey` and `ThresholdInvalid`. Behind a threshold signature stand as many signers as its key's threshold,
  and its rule is asked before it is verified.
- An epoch's optional group key, `GroupKey { scheme, bytes, threshold }`, given to `FoundEpoch` and `CertifyEpoch`,
  held in the epoch's record and written into its set's statement.
- `CombineShares { epoch, claim, shares }`, answered by `SharesCombined { signature }`: members' shares checked
  under their keys in the group key's scheme, at least its threshold of them, combined by the capability. It
  changes nothing.
- The capabilities `AggregateSignatures` and `ThresholdSignatures` -- verifying, verifying a share, combining.
- `SignerRows`, `ShareRows`, `RuleRows::met_by_threshold`, `Verifier::aggregate` and `Verifier::threshold`.

#### Changed
- `Capabilities` gains `aggregates` and `thresholds`; `Command::FoundEpoch` and `Command::CertifyEpoch` gain
  `group_key`; `EpochRecord` gains `group_key`; `Statement::epoch_set` takes the group key: each `None` or empty
  keeps 0.3.0's behaviour, but a literal must name it.
- `EvidenceRows::check` takes the rule and asks it, each shape at its own point.
- A kept claim remembers the evidence it was held on, of any shape.

#### Validation
- The toy scheme gains aggregates, threshold signatures and shares, injected for every shape; the matrix asks every
  command with evidence of every shape, in situations with group keys in three schemes, and `CombineShares`; the
  generator draws them all.

## [0.3.0] — 2026-11-29

### Published on crates.io

Slice 2, quorums, for IBFT. Conforms to the specification's version 0.3.0; its 22 new vectors are released beside
the 135 of 0.2.0, which it answers alike.

#### Added
- The rules `AtLeast { signers }` and `Named { signer }`, asked once every signature is genuine, and their failures,
  `RuleNotMet { signers }` -- the number behind the evidence -- and `NamedSignerAbsent { signer }`. A warrant names a
  rule, so an epoch's change may be certified by a quorum of the epoch before.
- A claim's optional slot, written in its statement after the digest.
- The verified claims' book: under a retention given at the origin, each claim held is kept once, the oldest forgotten
  past the retention, and shown in the checkpoint; evidence identical to a kept claim's is not verified again.
- `ShowEquivocations { kind, slot }`, answered by `EquivocationsShown`: each signer behind two or more kept claims of
  that kind and slot whose digests differ, with those digests.
- `RuleRows`, `VerifiedClaim`, `VerifiedBook` and `Equivocation`.

#### Changed
- `Claim` gains `slot`, `Fresh` gains `retention`, and `Checkpoint` gains `verified`: each `None` keeps 0.2.0's
  behaviour, but a struct literal must name it.
- `Rule` gains two values, and `Failure`, `Command` and `Output` each gain theirs.

#### Validation
- The ladder's tiers grow with the slice: rules, slots and the query in the matrix and the generator; a property that
  no more claims are kept than the retention; a cluster certifying its chain by a quorum; a memory test of a claim
  flood under a retention.

## [0.2.0] — 2026-11-29

### Published on crates.io

Slice 1, credentials, for a crash-tolerant protocol. Conforms to the specification's version 0.2.0 and answers its
135 vectors as written.

#### Added
- One entry point, `Padrino::new(origin, capabilities, observer)` and `process(command) -> receipt`: every command
  answered by a receipt numbered one more than the last, and reported with it to the observer.
- `TrustAuthority`, an operator's root trusted with its keys.
- `FoundEpoch` and `CertifyEpoch`: epochs from either root -- the authorities, or the epoch before -- consecutive
  and never changed once held.
- `PresentCredential`: a newcomer's credential checked, answered and recorded, admitted or refused with its failure.
- `RevokeMember`: a member no longer trusted, in any epoch, on the protocol's word.
- `VerifyClaim`: whether a claim -- a kind and a digest, opaque -- holds against the members of an epoch, by the rule
  `AnyMember`, answering the signers behind it.
- The queries `ShowEpoch` and `ShowBooks`, the checkpoint.
- Thirteen rejections and five failures, each naming the lowest member, scheme or signer at fault.
- The statements every signature covers, written by `padrino` (§6).
- The capabilities `SingleSignatures` and `SignatureBatches`, injected per scheme; a scheme's signatures checked in
  one batch when batches are injected for it, with the answer single signatures would give. `padrino` ships no
  adapter: the cryptography a deployment injects is its implementer's choice.
- The `Observer` trait and `NoOpObserver`.

#### Validation
- The specification's independent model, and the testing ladder's seven tiers: unit; conformance, with single
  signatures and with batches; the exhaustive matrix; properties over random sequences; a seeded cluster simulation;
  log replay; a counting allocator.

## [0.1.0] — 2026-11-27

### Published on crates.io

The name's placeholder: the purpose and the design so far, and an empty `no_std` crate with no API.
