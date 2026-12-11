# padrino: the design

Status: **built.** The four releases the order names, 0.2.0 to 0.5.0, were built and published on 2026-11-29, each
settling what it needed below, and a fifth, 0.6.0, the same day, at Raft's asking: a bound on the admissions book.
What is decided, what is proposed and what is still open are kept apart, so a proposal is never read as a decision.
Rewritten on 2026-11-29, when the owner settled what padrino is for and where its edges are.

The same day, release 0.2.0's vocabulary, commands and outputs were settled to build it, adding to what is decided
and contradicting none of it: [Settled for release 0.2.0](#settled-for-release-020). The decisions behind them are
the ADRs in [`ADRs/`](ADRs/README.md); every release only adds
([`P1-ADR-EverySliceOnlyAdds`](ADRs/P1-ADR-EverySliceOnlyAdds.md)), in the order the retired
[implementation plan](history/%5BIMPLEMENTED%5D%20IMPLEMENTATION-PLAN.md) set;
what the protocols in view ask is [`INVENTORY.md`](INVENTORY.md).

`notary` was the fourth bookkeeper's working title until 2026-11-27; the siblings name it padrino since 2026-11-29.

---

## What it is for

padrino serves any consensus protocol that must trust something it cannot see. Four are its targets, in this order:

| protocol | what it asks of padrino | when |
|---|---|---|
| Raft | who may join, on whose word; a member removed, revoked; a server that lost its storage, back under a new identity; the keys behind its transports' certificates | first, release 0.2.0 |
| IBFT | every message's signature; certificates of individual signatures, a quorum or one named signer; the validator set changed at a stated height, certified by the set before | next, release 0.3.0 |
| HotStuff | quorum certificates as one aggregate or one threshold signature; votes combined into a certificate; timeout certificates; reconfiguration | later, release 0.4.0 |
| HoneyBadger BFT | the common coin's shares; decryption shares; a fresh key generation on every change of the set | furthest, release 0.5.0 |

None is named in padrino. Each protocol translates for it at one integration point, as it does for the other three
bookkeepers.

---

## Decided

### The one question it answers

**Does this claim hold, given this evidence, checked against this epoch's signers, by this rule?**

- **A claim** is a kind and a digest: "this block at this height", "this server may join", "the coin of this round".
  The kind is a tag the protocol chooses and padrino never interprets, as faction never interprets a peer's id.
- **Evidence** is signatures, in one of three shapes:
  - individual signatures, one a signer, each tagged with its scheme;
  - an aggregate: one signature in one scheme, and which signers it stands for;
  - a threshold signature: one signature under the group's key, in that key's scheme.

  Shares, partial signatures, are no shape of evidence: they are checked and combined into a threshold signature, as
  settled for 0.4.0.
- **The signer set** is the one padrino holds for an epoch: each member and its keys, and the group's key where the
  epoch has one.
- **The rule** is the protocol's: at least k distinct signers -- a quorum, or F+1 -- one named signer, such as a
  round's proposer, or any member.
- **The answer** says that the claim holds and which signers stand behind it, or why it does not.

**Verifying and recording are one step, never interrupted, synchronous and `no_std`.** A claim is recorded only as
verified, and nothing reads a record half-made.

### Epochs and the two trust roots

- **Every signer set belongs to an epoch,** and the next epoch's set is a claim like any other.
- **An operator's certificate authority:** a root key certifies each member, its keys and its epochs.
- **A self-certifying chain:** the founding set, and each later epoch's set certified by a rule over the epoch
  before. One shape serves a validator set changed at a stated height, a reconfiguration, the output of a fresh key
  generation, and a member vouching for a newcomer -- the sponsor of the name.
- **Both may serve one deployment:** the authority for who a node is, the chain for who is admitted.

### Where its edges are

- **In:**
  - verifying signatures, alone or in batches, with the same answer however the adapter checks them -- on a CPU, or
    offloaded to an accelerator;
  - combining verified shares into the signature they make: that takes public material only, so padrino still
    signs nothing;
  - checking a key generation's transcript, and recording the group key it yields as the next epoch's;
  - checking that a decryption share is genuine;
  - the keys behind a transport's certificates;
  - the books (below).
- **Out:**
  - **producing a signature or a share.** padrino verifies and never signs: keys stay with the node, or with a
    board's secure element;
  - running a key generation, which is a protocol of its own;
  - encrypting, and combining decryption shares into the plaintext: that is the protocol's own cryptography;
  - deciding what befalls a signer caught equivocating: padrino says that it did, never what follows;
  - the integrity of data on its way, which a digest port answers, as it does for the siblings.

### The books

- **Epochs, admissions and revocations,** from release 0.2.0: each epoch's set and how it was certified, each
  credential presented and its answer, each member revoked.
- **Verified claims, with a bounded retention,** from release 0.3.0: a certificate seen twice is checked once.
- **Equivocation,** from release 0.3.0: whether a signer has signed two conflicting claims in one slot, asked of the
  verified claims' books.
- **The admissions under an optional bound,** from release 0.6.0: a deployment facing untrusted newcomers keeps the
  latest, so a flood of forged credentials cannot grow the book without end.

### Cryptography, injected by capability

A deployment injects the capabilities it can afford, each a trait of its own: single signatures; batches; aggregates;
threshold signatures, with shares checked and combined; key generations, checking a transcript; decryption shares.
padrino names no scheme. Keys and signatures are opaque bytes tagged with a scheme identifier, and evidence in a
scheme the deployment did not inject is refused, never guessed at. It is the first of the four bookkeepers with a
behavioural dependency: the others are generic over values they never interpret.

### The order

- **padrino was built next,** at the owner's word of 2026-11-29, which superseded the earlier "after the protocol it
  first serves has its seven-board hardware cluster"; the four releases below were built and published that day.
- **The specification covers all four targets from the start,** so the model is never reshaped; **the code grows as
  each target needs it:**
  - **0.2.0, for Raft:** epochs from either root, admission, revocation, single signatures and their batches, the
    books of epochs, admissions and revocations, the observer and the conformance vectors;
  - **0.3.0, for IBFT:** the rules over individual signatures, a quorum and a named signer; epoch changes certified
    by a quorum; the verified claims' books and the equivocation query -- an adapter that accepts everything, for
    measurements that take verification out of the loop, being an implementer's;
  - **0.4.0, for HotStuff:** aggregates and threshold signatures, shares checked and combined, a group's key for
    each epoch;
  - **0.5.0, for HoneyBadger BFT:** the common coin's shares, key-generation transcripts, decryption shares;
  - **0.6.0, for Raft again,** at its asking: a bound on the admissions book, as Raft admits self-joining servers
    by credential.

### What a microcontroller can afford is measured, not assumed

Aggregate and threshold signatures rest on pairings, far slower than Ed25519 on a microcontroller. Which capabilities
a board injects is decided on its measured costs; a protocol that needs pairings on a board may need another scheme,
or the accelerator adapter.

### Testing

Conformance vectors use a toy scheme, so the model is tested apart from any real cryptography. padrino ships no
adapter: which cryptography a deployment injects is its implementer's choice (the owner's word, 2026-11-29), and the
implementer tests theirs against its scheme's published known-answer vectors, such as RFC 8032's for Ed25519.

---

## Settled for release 0.2.0

Settled on 2026-11-29 to build release 0.2.0, the first target's. Where an item below settles something the
sections after it leave proposed or open, it says so; those settlements await the owner's review.

### The vocabulary

The words are padrino's own, so they read the same whatever the protocol; each is one protocol's in the table of words
left out.

| word | meaning |
|---|---|
| **scheme** | a number tagging a key or a signature with the scheme it is in; the deployment chooses it, padrino never interprets it |
| **key** | a scheme and its bytes: a public key |
| **member** | an id in an epoch's set, with its keys, at most one a scheme |
| **epoch** | a number and its set of members, with how it was established: founded, or certified |
| **authority** | an id and its keys, trusted outside the epochs: an operator's root |
| **root** | where a warrant's evidence is checked: against the authorities, or against an epoch's members -- the chain |
| **claim** | a kind, a number the protocol chooses, and a digest, bytes, and from 0.3.0 optionally a slot; never interpreted |
| **slot** | where in a protocol's run a claim was made -- a height and a round, a view -- as one number the protocol chooses; from 0.3.0 |
| **statement** | the bytes a signature covers, written by padrino: a claim, an epoch's set, a credential |
| **signature** | a signer, a scheme and bytes |
| **signer** | the member, or the authority, whose signature evidence carries |
| **evidence** | signatures in one of the specification's shapes; in 0.2.0, individual signatures, one a signer |
| **rule** | what evidence must show once every signature in it is genuine; in 0.2.0, any member |
| **warrant** | a root, a rule and evidence: what certifies an epoch's set or a credential |
| **newcomer** | an id asking to join, presenting a credential |
| **sponsor** | a member whose signature warrants a newcomer's credential, under the chain |
| **credential** | what a newcomer presents: itself, its keys, the epoch it is presented in, and a warrant |
| **admission** | a credential presented and its answer, admitted or refused |
| **revocation** | a member no longer trusted, in any epoch |
| **failure** | why evidence does not make what it backs hold |
| **books** | the authorities, the epochs, the admissions and the revocations |
| **checkpoint** | the books written out, `ShowBooks`'s answer |
| **instance**, **receipt**, **observer** | as in the siblings |

| left out | why | padrino says |
|---|---|---|
| term, height, round, view | each is one protocol's | epoch, kind, slot |
| leader, follower, candidate, proposer, validator, replica | roles | member, signer, newcomer |
| block, log, entry, index, commit, prepare, vote, ballot | what is decided and how | claim, digest |
| quorum, majority, supermajority | rules | rule |
| certificate, seal, proof | evidence, in one protocol's words | evidence, warrant |

`slot` was left out of 0.2.0 only: 0.3.0 brings it in, as the claim's, for the equivocation query.

### Commands and outputs

Commands are imperative and outputs past participle. One entry point, `process(command) -> receipt`:

| command | answered with |
|---|---|
| `TrustAuthority { authority, keys }` | `AuthorityTrusted` |
| `FoundEpoch { epoch, members }` | `EpochFounded` |
| `CertifyEpoch { epoch, members, warrant }` | `EpochCertified`, or `EvidenceFailed(failure)` |
| `PresentCredential { newcomer, keys, epoch, warrant }` | `NewcomerAdmitted`, or `EvidenceFailed(failure)`, either recorded |
| `RevokeMember { member }` | `MemberRevoked` |
| `VerifyClaim { epoch, claim, rule, evidence }` | `ClaimHeld { signers }`, or `EvidenceFailed(failure)` |
| `VerifyAuthorityClaim { claim, rule, evidence }` (0.7.0) | `ClaimHeld { signers }`, or `EvidenceFailed(failure)` |
| `ShowEpoch { epoch }` | `EpochShown { record }` |
| `ShowBooks` | `BooksShown { checkpoint }` |

A command that cannot be asked is `CommandRejected(rejection)` and changes nothing:

| command | rejections |
|---|---|
| trusting an authority | a scheme repeated in its keys; already trusted |
| founding an epoch | no members; a member repeated; a scheme repeated in a member's keys; already founded; a revoked member |
| certifying an epoch | as founding, but already founded; no signatures; a signer repeated; not the next epoch, carrying the latest; no preceding epoch, under the chain with none held |
| presenting a credential | a scheme repeated; no signatures; a signer repeated; the epoch not held; the newcomer revoked; the newcomer already a member |
| revoking a member | already revoked |
| verifying a claim | no signatures; a signer repeated; the epoch not held |
| showing an epoch | the epoch not held |

Evidence that is askable and fails is `EvidenceFailed`, naming the first fault and the lowest signer or scheme at
fault: an unknown signer; a revoked signer; a scheme not injected; a key not held in the signature's scheme; a
signature that does not verify.

The checkpoint holds the instance id, the authorities, every epoch's record, every admission in the order presented,
the members revoked, and the next receipt's number.

### The types later releases add to

| type | 0.2.0 | added later, never changed |
|---|---|---|
| evidence | `Individual { signatures }` | `Aggregate`, `Threshold` (0.4.0); shares are commands' own, `CombineShares` (0.4.0) and `CheckDecryptionShares` (0.5.0) |
| rule | `AnyMember` | `AtLeast { signers }`, `Named { signer }` (0.3.0) |
| root | `Authority`, `Chain` | -- |
| failure | five | `RuleNotMet`, `NamedSignerAbsent` (0.3.0); `NoGroupKey`, `AggregateInvalid`, `ThresholdInvalid` (0.4.0); `TranscriptInvalid` (0.5.0) |
| fresh | the instance id | an optional retention (0.3.0); an optional admissions bound (0.6.0); ascending epochs and an optional epochs bound (0.7.0) |
| claim | kind, digest | an optional slot (0.3.0) |
| an epoch's record | members, certification | an optional group key (0.4.0) |
| checkpoint | five books and the next receipt | optional verified claims, with their retention (0.3.0); the transcripts held (0.5.0); the admissions bound, when given (0.6.0); whether the epochs ascend, when they do, and the epochs bound, when given (0.7.0) |
| capabilities | single signatures, batches | aggregates, threshold signatures (0.4.0); key generations, decryption shares (0.5.0) |

### What this settles of the sections below

- **Laid out as the siblings are** (proposed): yes -- a specification first, its model and vectors, numbered receipts
  and an observer.
- **Generic over the peer id** (proposed): not in 0.2.0. A statement binds every member's id, so padrino writes it as
  bytes, which a marker trait cannot: member ids are u64, as cartel's
  ([`P1-ADR-MembersAreNumbers`](ADRs/P1-ADR-MembersAreNumbers.md)). For the owner's review.
- **Revocation** (the books, decided; its warrant not stated): the protocol's word in 0.2.0, permanent and in every
  epoch ([`P1-ADR-ARevocationIsTheProtocolsWord`](ADRs/P1-ADR-ARevocationIsTheProtocolsWord.md)). For the owner's
  review.
- **The bytes a signature covers** (not stated): padrino's statements, with a prefix and a tag
  ([`P1-ADR-SignaturesCoverPadrinosStatements`](ADRs/P1-ADR-SignaturesCoverPadrinosStatements.md)).
- **Evidence with one bad signature among good ones** (not stated): it fails
  ([`P1-ADR-EvidenceHoldsWhollyOrNotAtAll`](ADRs/P1-ADR-EvidenceHoldsWhollyOrNotAtAll.md)).
- **How a transport presents its certificate** (open): 0.2.0 needs only the raw key -- an epoch's record gives each
  member's keys, and `VerifyClaim` checks a signature made with one. A standard certificate format stays open.
- **The slot and the verified claims' retention** (proposed): settled for 0.3.0, below.
- **The admissions book's bound**: none in 0.2.0; an optional bound later, its absence 0.2.0's unbounded book.
  Settled for 0.6.0, below.

---

## Settled for release 0.3.0

Settled on 2026-11-29 to build release 0.3.0, IBFT's, on the owner's word to build every slice in turn; for the
owner's review.

- **The rules** are `AtLeast { signers }`, met by at least that many signers behind the evidence -- a quorum -- and
  `Named { signer }`, met when the evidence names that signer. They are asked once every signature is genuine, after
  the five faults of the evidence, and fail with `RuleNotMet { signers }`, carrying the number behind the evidence,
  and `NamedSignerAbsent { signer }`. A warrant names a rule as a claim does, so an epoch's change certified by a
  quorum is `CertifyEpoch` under the chain with `AtLeast`.
- **A claim's slot** is optional, one number the protocol chooses. The claim's statement writes it after the digest,
  and only when given, so every statement 0.2.0 wrote is written alike.
- **The verified claims' book** is kept only under a retention the deployment states at the origin, with no default:
  without one nothing is kept and the checkpoint shows no book. A claim held is kept once -- its epoch, the claim, the
  signers behind it -- and the oldest is forgotten past the retention, so the book never holds more.
- **A certificate seen twice is checked once:** evidence identical, signature for signature, to the evidence a kept
  claim was held on is not verified again. Every other row still applies; only the capabilities are spared.
- **The equivocation query** is `ShowEquivocations { kind, slot }`, answering `EquivocationsShown`: each signer behind
  two or more kept claims of that kind and slot whose digests differ, with those digests. It sits in the
  specification's §13, beside `VerifyClaim`, so no section is renumbered.
- **The accept-everything adapter** the order listed is an implementer's: padrino ships no adapter.

---

## Settled for release 0.4.0

Settled on 2026-11-29 to build release 0.4.0, HotStuff's; for the owner's review.

- **The aggregate** names its scheme beside its signers and signature, as an individual signature names its own; it
  runs the same signer rows, then `AggregateInvalid`.
- **The threshold signature** carries no scheme: it is in its group key's. It names no signer; behind it stand as
  many as the key's threshold, so `AtLeast` is met up to that, `Named` never, and the rule is asked before the
  signature is verified, the key saying what it can show. Without a group key -- under the authority, or in an
  epoch without one -- it fails `NoGroupKey`.
- **The group key** is a scheme, bytes and a threshold, optional on `FoundEpoch` and `CertifyEpoch`, written in the
  epoch set's statement after its members, so the certification covers the key it brings.
- **Combining shares** is `CombineShares`: each share checked under its member's key in the group key's scheme --
  the member's share key is its key in that scheme -- too few failing as a quorum short, and the combination left to
  the capability. The combined signature is not verified again: whoever presents it as `Threshold` evidence has it
  checked there. It changes nothing.
- **The toy scheme** makes an aggregate the toy signatures of its signers one after another, a threshold signature
  the group key's, a share its member's, and any shares combine to the group key's: checkable by eye, and no
  cryptography.

---

## Settled for release 0.5.0

Settled on 2026-11-29 to build release 0.5.0, HoneyBadger BFT's; for the owner's review.

- **The common coin** needs no command of its own: it is a threshold signature over a claim the protocol names -- its
  kind the coin's, its digest the round's -- its shares combined by `CombineShares` as any claim's. What value the
  coin takes from the signature is the protocol's.
- **A key generation's transcript** is recorded by `RecordTranscript { epoch, scheme, transcript }`, for the epoch
  after the latest, run by the latest epoch's members: the key generations capability, given their keys in the
  scheme in ascending order of id and the transcript, yields the group key and its threshold, or none --
  `TranscriptInvalid`. A transcript is recorded once per epoch, `TranscriptAlreadyRecorded` after, and it is
  answered with the group key it yields.
- **The group key is held until its epoch is certified,** which takes it: a certification bringing no group key has
  the transcript's written in its set's statement and held in its record, and one bringing another is refused,
  `GroupKeyContested`, so the members who ran the key generation and the members who certify agree on the key. The
  checkpoint shows the transcripts held, when any is.
- **Checking a decryption share is a capability of its own,** decryption shares, beside the threshold signatures:
  `CheckDecryptionShares { epoch, ciphertext, shares }` checks each share under its member's key in the group key's
  scheme over the ciphertext, runs the rows `CombineShares` runs, and answers the signers. padrino never decrypts
  and never combines decryption shares: that is the protocol's cryptography. It changes nothing. This settles the
  open point it was.
- **The toy scheme** makes a transcript the members' keys one after another, then the group key's bytes, counted,
  then its threshold, and a decryption share its member's key followed by the ciphertext.

---

## Settled for release 0.7.0

Settled on 2026-12-11 to build release 0.7.0, at IBFT's asking (its step 10, keys by certificate, the owner's word of
the same day): IBFT numbers its validator sets by the height each is in force from, so its epochs have gaps; a node
checks a signature in the epoch in force alone, and a long chain's changes would grow the books without end; and an
operator's removal of a validator, or its rotation of a key, is the authority's word on a claim, neither an epoch's
certification nor a credential. Every part is additive
([`P1-ADR-EverySliceOnlyAdds`](ADRs/P1-ADR-EverySliceOnlyAdds.md)): every released vector answers alike.

- **Ascending epochs** are the instance's choice, `Fresh`'s `ascending_epochs`: each certified epoch above the latest,
  at any distance, the epoch before it the latest held -- which for consecutive epochs it already is, so
  [`P1-ADR-EverySignerSetBelongsToAnEpoch`](ADRs/P1-ADR-EverySignerSetBelongsToAnEpoch.md)'s rejection of gaps, for
  the ambiguity of "the epoch before", is answered rather than reversed. An instance not given them refuses a gap as
  before. An epoch not above the latest is a rejection of its own, `NotAboveTheLatest { latest }`, the row
  `epoch-not-above`, for a certification and a transcript alike. A transcript held for an epoch below one certified is
  no longer held: no certification can take it now.
- **The epochs bound** is `Fresh`'s `epochs_bound`, as the admissions bound is: the most epochs held, the oldest
  forgotten as the next is held. The latest is never forgotten -- the chain certifies by it -- so a bound of 0 holds it
  alone, as a bound of 1 does, unlike the admissions'. An epoch forgotten is not held: no new row, `epoch-not-held`
  answers it. The memory tier holds a long chain under a bound to what a short one holds.
- **A claim on the authorities' word** is a command of its own, `VerifyAuthorityClaim { claim, rule, evidence }`,
  rather than a root on `VerifyClaim`, whose epoch it would leave meaningless: the claim's statement, its evidence
  checked against the authorities by §7's rows, `ClaimHeld` its answer, the row `authority-claim-held`. A revoked
  member is no reason to fail -- authorities are no epoch's -- and a threshold signature fails as `NoGroupKey`. It is
  not kept among the verified claims, each of which is an epoch's.
- **The checkpoint** shows `ascending_epochs` when they ascend and `epochs_bound` when given, so no released final state
  changes.

---

## Settled for release 0.6.0

Settled on 2026-11-29 to build release 0.6.0, at Raft's asking: Raft admits self-joining servers by a credential in
place of its allow-list, anyone may send a join request, and every state Raft keeps that grows is bounded. For the
owner's review.

- **The admissions bound** is `admissions_bound`, `Fresh`'s optional member beside the retention: the most admissions
  the instance keeps. It is named for the book it bounds, as the plan and the specification's §16 named it: not
  `admissions`, the name the checkpoint gives the book itself, nor a retention, whose absence keeps no claim where
  this bound's keeps every admission. It has no default: without one the book is unbounded, as from 0.2.0 to 0.5.0,
  and every released vector answers alike.
- **Once the admissions number the bound, the oldest is forgotten as the next is recorded,** so the book never holds
  more: the verified claims' retention, applied to the admissions. A bound of 0 keeps none, as a retention of 0 keeps
  no claim.
- **No new row.** A credential is answered and recorded with its answer, admitted or refused, as before; a rejected
  one is not recorded, so it forgets nothing. No row reads the admissions, so forgetting one changes no answer. Under
  a flood of forged credentials the oldest admissions are pushed out, genuine ones among them: the book's bound is
  kept, at the cost of the older record, and an admission never made anyone a member.
- **The checkpoint shows the bound,** as `admissions_bound` beside the admissions, written only when the instance is
  given one, for three reasons: the verified claims' book shows its retention, and the two bounds read alike; a
  checkpoint tells a bounded book from a whole one, which three admissions alone cannot say; and restoring from a
  checkpoint, a later origin, needs every bound the books were kept under, as it needs the instance id and the
  retention. Absent, it is omitted, so no released final state changes.
- **The tiers:** the property tier holds a bounded instance to the latest admissions an unbounded one holds, and to
  every answer alike; the memory tier measures a flood of forged credentials under a bound, as it measures a flood of
  claims under a retention. No ADR records it: the retention had none either, and
  [`P1-ADR-AnAdmissionIsRecordedNotGranted`](ADRs/P1-ADR-AnAdmissionIsRecordedNotGranted.md), which foresaw the bound,
  now says it is given.

---

## Proposed, to confirm when the specification is written

- **Laid out as the siblings are:** a specification first, with its model, vectors and conformance suite; a
  numbered receipt for every call, and an observer told each call and its answer; generic over the peer id, as
  faction is since its phase 6. Settled for 0.2.0: laid out so, but not generic -- member ids are u64.
- **A slot is the claim's,** stated by the protocol beside its kind -- a height and a round, a view -- so that the
  equivocation query compares only claims of one slot. Settled for 0.3.0.
- **The verified claims' retention is stated by the deployment,** as beggar's is, with no default. Settled for 0.3.0.

---

## Open

- Where the keys live on a microcontroller.
- Which capabilities each board can afford, once measured.
- How a transport presents its certificate to padrino: a standard certificate format, or the raw key and its proof.
- The cluster simulation and the memory tier ask individual signatures and quorums only: aggregates, threshold
  signatures, transcripts and decryption shares are tested by every other tier, not yet by these two.

---

## What waits on it

- Admitting a server beyond an allow-list.
- A server that lost its storage, rejoining as a new member.
- Revoking and rotating a member's transport certificate.
- Validators admitted, removed and changed with their keys certified, rather than derived.
- Later: nodes running in browsers, each admitted on its own credentials.
