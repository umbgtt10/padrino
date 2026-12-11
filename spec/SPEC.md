# padrino — the specification

**Version 0.7.0.** The four parts of this specification are versioned together: this prose, the data model in
[`schema.json`](schema.json), the decision table in [`matrix.json`](matrix.json) and the conformance vectors in
[`vectors/`](vectors/). It is normative; the `padrino` crate is one implementation of it, and where the two disagree the
specification is right
([`P0-ADR-SpecificationIsNormativeCrateIsReference`](../docs/ADRs/P0-ADR-SpecificationIsNormativeCrateIsReference.md)).

**What 0.2.0 covers:** an instance, created fresh with the capabilities it is injected with and the observer it
reports every call to; the authorities it trusts; epochs from either root, founded and certified; admission, a
newcomer's credential presented, answered and recorded; revocation; a claim checked by individual signatures under
the rule any member; the queries `ShowEpoch` and `ShowBooks`, the checkpoint; the statements every signature covers;
and the toy scheme the vectors are signed in.

**What 0.3.0 adds:** the rules `AtLeast { signers }` and `Named { signer }` and their failures, so an epoch's change, a
credential or a claim may be warranted by a quorum or by one signer named; a claim's optional slot; the verified
claims' book, kept with a retention the deployment states, a claim's evidence seen twice verified once; and the
equivocation query, `ShowEquivocations`. Every vector of 0.2.0 is answered alike.

**What 0.4.0 adds:** the evidence `Aggregate`, one signature over many signers' keys, and `Threshold`, one signature
under an epoch's group key; an epoch's optional group key, bound into its set's statement; shares checked and combined,
`CombineShares`; and the capabilities for aggregates and threshold signatures. Every vector of 0.2.0 and 0.3.0 is
answered alike.

**What 0.5.0 adds:** key-generation transcripts, `RecordTranscript`, the group key one yields held for the next epoch,
which its certification takes; decryption shares checked, `CheckDecryptionShares`; the common coin, a threshold
signature over a claim the protocol names, its shares combined as any claim's; and the capabilities for key
generations and decryption shares. Every vector of 0.2.0 to 0.4.0 is answered alike.

**What 0.6.0 adds:** an admissions bound, given at the origin beside the retention: the most admissions the instance
keeps, the oldest forgotten as the next is recorded, every credential still answered and recorded as before; and the
bound in the checkpoint. Every vector of 0.2.0 to 0.5.0 is answered alike.

**What 0.7.0 adds:** for a protocol that numbers its signer sets as it runs -- a validator set by the height it is in
force from -- epochs that ascend with gaps, the instance's choice at its origin, the epoch before a certified one being
the latest held; an epochs bound, given at the origin beside the admissions bound: the most epochs the instance holds,
the oldest forgotten as the next is held, the latest never; and a claim checked against the authorities,
`VerifyAuthorityClaim`, for the word of an operator who is no epoch's member. Every vector of 0.2.0 to 0.6.0 is
answered alike. What later versions add is §16.

## 1. Conventions

**Every u64 is a string of decimal digits**, with no sign, no leading zero and no exponent, its value within
`0..=18446744073709551615`. Many JSON parsers read numbers as 64-bit floats, exact only to 2⁵³.

**Every byte string is a string of lowercase hexadecimal digits**, two to a byte, the empty string for no bytes: a
key's bytes, a signature's bytes, a claim's digest. Byte strings are compared byte by byte.

**Every value of an enumeration is an object with exactly one member**, named for the value: `{"ShowBooks": {}}`,
`{"CommandRejected": {"RepeatedMember": {"member": "3"}}}`. A value that carries nothing carries the empty object.

**Names are the vocabulary's** ([`DESIGN.md`](../docs/DESIGN.md), settled for release 0.2.0 and extended by each release
since). Commands are imperative and outputs past participle.

**Canonical order.** Wherever an answer or a statement lists them:
- members, authorities, signers and revoked members come in ascending order of their ids;
- a holder's keys come in ascending order of their schemes;
- epochs come in ascending order;
- admissions come in the order they were presented.

The order a command gives its lists in does not matter, unless a row says it does. An answer has exactly one form,
so two implementations' logs of the same calls are identical.

**Growth.** A member a later version adds to a form is omitted wherever it holds the value that keeps this version's
behaviour, and a field a later version adds to a statement (§6) is written only when given. Every answer this
version gives, and every statement it writes, is therefore given and written the same by every later version, and
every vector released here passes unchanged there
([`P1-ADR-TheEvidenceShapesAreLeftOpen`](../docs/ADRs/P1-ADR-TheEvidenceShapesAreLeftOpen.md)).

## 2. An instance

**An instance is created fresh**, with an instance id, optionally a retention -- the most verified claims it keeps (§5)
-- from 0.6.0 optionally an admissions bound -- the most admissions it keeps (§5) -- from 0.7.0 optionally ascending
epochs -- epochs certified with gaps between them (§5) -- and optionally an epochs bound -- the most epochs it holds
(§5) -- the capabilities it is injected with (§4), and an observer (§3). The instance id is a node and an incarnation; it tells one instance's receipts from
another's. The caller guarantees that an incarnation never repeats for its node: a node that restarts is a new instance
([`P1-ADR-TheLogIsTheRecord`](../docs/ADRs/P1-ADR-TheLogIsTheRecord.md)).

**A fresh instance** trusts no authority, holds no epoch, has recorded no admission, revoked no member and kept no
verified claim, and its first receipt is number 1.

## 3. One entry point, one output

**Every call is a command, and every command is answered with a receipt**: an output and a number. The number is
one more than the instance's previous receipt's, the first being 1, whatever the output
([`P1-ADR-OneEntryPointOneOutput`](../docs/ADRs/P1-ADR-OneEntryPointOneOutput.md)).

**The answer is total and deterministic.** Every command has exactly one output in every state, given by the first
row of [`matrix.json`](matrix.json) that applies to it, in the matrix's order. The same state, the same capabilities
and the same command give the same receipt.

**Every call is reported to the instance's observer**, told the command and its receipt, exactly once, by the time
the receipt is returned. The observer answers nothing, so it cannot change an output
([`P1-ADR-EveryCallIsObserved`](../docs/ADRs/P1-ADR-EveryCallIsObserved.md)).

**Three kinds of output:**
- what happened, when the command takes effect or a query is answered;
- **`EvidenceFailed`**, carrying a failure: the command was well formed and could be asked, and its evidence does not
  make it hold (§7);
- **`CommandRejected`**, carrying a rejection: the command could not be asked -- its form is wrong, or it contradicts
  the books.

**A rejection changes nothing** but the receipt number, and neither does a query. **A failure changes nothing** but
the receipt number, except that a credential's failure is recorded as its answer (§11).

**An output says what happened, never what was asked.** The command is beside it in the log.

## 4. Cryptography, injected

padrino verifies and never signs
([`P0-ADR-PadrinoVerifiesNeverSigns`](../docs/ADRs/P0-ADR-PadrinoVerifiesNeverSigns.md)).

**A scheme is a u64** tagging a key or a signature with the scheme it is in. padrino never interprets it: the
deployment chooses which number stands for which scheme. **A key** is a scheme and bytes, a public key; **a
signature** is a scheme and bytes.

**An instance is injected with capabilities**, each for one scheme
([`P0-ADR-CryptographyIsInjectedByCapability`](../docs/ADRs/P0-ADR-CryptographyIsInjectedByCapability.md)):
- **single signatures**: given a key's bytes, a statement and a signature's bytes, whether the signature verifies;
- **batches**: given several of those, whether each verifies -- the answer single signatures would give it;
- **aggregates**, from 0.4.0: given several keys' bytes, in ascending order of their signers, a statement and an
  aggregate signature's bytes, whether it verifies;
- **threshold signatures**, from 0.4.0: given a group key's bytes, a statement and a signature's bytes, whether it
  verifies; given a member's key, a statement and a share's bytes, whether the share verifies; and given a group key's
  bytes, a statement and shares, in ascending order of their signers, the threshold signature they combine to;
- **key generations**, from 0.5.0: given the keys of the members that ran a key generation, in ascending order of
  their ids, and its transcript, the group key and threshold it yields, or none if it does not hold;
- **decryption shares**, from 0.5.0: given a member's key, a ciphertext and a decryption share's bytes, whether the
  share verifies. padrino never decrypts and never combines decryption shares.

**A scheme is injected for a shape of evidence** when a capability it needs is injected for it: an individual
signature's, single signatures or batches; an aggregate's, aggregates; a threshold signature's or a share's, threshold
signatures; a transcript's, key generations; a decryption share's, decryption shares. Evidence in a scheme not injected
for its shape fails (§7). padrino checks the signatures of one scheme in a piece of evidence as one batch when batches
are injected for that scheme, and one by one otherwise; **the answer is the same however they are checked**
([`P1-ADR-BatchesAnswerAsSingles`](../docs/ADRs/P1-ADR-BatchesAnswerAsSingles.md)). Given two capabilities of one kind
for one scheme, the first is used.

## 5. The books

**The authorities** are the signers the instance trusts outside the epochs: each an id and its keys, trusted by
`TrustAuthority` (§8).

**The epochs** are signer sets, each with its record:
- **the epoch**, a u64;
- **its members**: each an id and its keys, distinct, in ascending order;
- **its group key**, from 0.4.0, when it has one: a scheme, bytes and a threshold -- the fewest members whose shares
  combine to a signature under it;
- **its certification**: `Founded`, or `Certified` with the root, the rule and the signers that certified it.

The epochs held are consecutive: **the latest** is the highest; a founded epoch is the first, and each certified epoch
is one more than the latest before it
([`P1-ADR-EverySignerSetBelongsToAnEpoch`](../docs/ADRs/P1-ADR-EverySignerSetBelongsToAnEpoch.md)). From 0.7.0, an
instance given **ascending epochs** holds them ascending instead: each certified epoch is above the latest before it,
at any distance, and the epoch before it is that latest. An epoch, once held, never changes.

**The epochs bound**, from 0.7.0, when the instance is given one: once the epochs held number the bound, the oldest is
forgotten as the next is held, so they never number more -- but the latest is never forgotten, so a bound of 0 holds
it alone, as a bound of 1 does. An epoch forgotten is not held: a command naming it is answered as for an epoch never
held. Without a bound every epoch is held.

**The admissions** are the credentials presented, each with its answer, in the order presented (§11). From 0.6.0,
when the instance is given an admissions bound, they are kept under it: once they number the bound, the oldest is
forgotten as the next is recorded, so they never number more, and a bound of 0 keeps none. Without a bound every
admission is kept. No row reads the admissions, so forgetting one changes no answer.

**The revocations** are the members revoked, each once (§12).

**The transcripts**, from 0.5.0, are the group keys key generations yielded (§10), each for the next epoch, held
until that epoch is certified, which takes it.

**The verified claims** are the claims held (§13), each its epoch, the claim and the signers behind it, in the order
held, never two of the same epoch, claim and signers -- kept only when the instance is given a retention. Once they
number the retention, the oldest is forgotten as the next is kept, so they never number more. Without a retention none
is kept, and the book is not shown.

**Keys.** A holder -- a member, an authority, a newcomer -- holds at most one key a scheme. A holder may hold none.

## 6. Statements

**Every signature padrino verifies covers a statement**, bytes written as this section says
([`P1-ADR-SignaturesCoverPadrinosStatements`](../docs/ADRs/P1-ADR-SignaturesCoverPadrinosStatements.md)).

**The parts a statement is written from:**
- **a u64**: eight bytes, the most significant first;
- **bytes**: their number, as a u64, then the bytes;
- **keys**: their number, as a u64, then each key in ascending order of scheme: its scheme, as a u64, then its bytes;
- **members**: their number, as a u64, then each member in ascending order of id: its id, as a u64, then its keys.

**Every statement begins** with the seven bytes of the ASCII `padrino`, `70 61 64 72 69 6e 6f`, then one byte that
names it:

| statement | byte | then |
|---|---|---|
| a claim's | `01` | its kind, as a u64; its digest, as bytes; its slot, as a u64, written only when the claim has one |
| an epoch's set | `02` | the epoch, as a u64; its members; its group key, written only when it has one: its scheme, as a u64, its bytes, as bytes, and its threshold, as a u64 |
| a credential's | `03` | the epoch it is presented in, as a u64; the newcomer, as a u64; the newcomer's keys |

For example, the statement of the claim of kind 7 and digest `abcd` is
`70616472696e6f01` `0000000000000007` `0000000000000002` `abcd`.

## 7. Evidence, rules and warrants

**Evidence** is signatures, in one of the shapes this specification names. It names three, the last two from 0.4.0:
- **`Individual { signatures }`**: signatures each made by one signer, each a signer's id, a scheme and bytes;
- **`Aggregate { scheme, signers, signature }`**: one signature in `scheme`, aggregated over the keys the signers hold
  in it;
- **`Threshold { signature }`**: one signature under the group key of the epoch the set is, in its scheme. It names no
  signer.

**A rule** is what evidence must show once every signature in it is genuine. It names three, the last two from 0.3.0:
- **`AnyMember`**: at least one signature;
- **`AtLeast { signers }`**: at least `signers` signers behind the evidence -- a quorum;
- **`Named { signer }`**: the evidence names `signer` among its signers.

**A warrant** is a root, a rule and evidence: what certifies an epoch's set or a credential. **The root** names the
signer set the evidence is checked against
([`P1-ADR-TwoTrustRootsInOneDeployment`](../docs/ADRs/P1-ADR-TwoTrustRootsInOneDeployment.md)):
- **`Authority`**: the authorities;
- **`Chain`**: an epoch's members -- for an epoch's certification, the epoch before it; for a credential, the epoch
  it is presented in.

A claim's evidence (§13) is checked against the members of the epoch it names.

**The evidence's form** is checked with the rest of the command, before the books:

| row | situation | output |
|---|---|---|
| `no-signatures` | the evidence holds no signature, or aggregates no signer | `CommandRejected(NoSignatures)` |
| `repeated-signer` | the evidence names a signer more than once | `CommandRejected(RepeatedSigner { signer })`, the lowest such signer |

A threshold signature names no signer, so neither row applies to it.

**The evidence itself** is checked after the books, against the signer set and the statement (§6), in this order
([`P1-ADR-EvidenceHoldsWhollyOrNotAtAll`](../docs/ADRs/P1-ADR-EvidenceHoldsWhollyOrNotAtAll.md)):

| row | situation | output |
|---|---|---|
| `unknown-signer` | a signer is not in the set | `EvidenceFailed(UnknownSigner { signer })`, the lowest such signer |
| `signer-revoked` | the set is an epoch's, and a signer is revoked | `EvidenceFailed(SignerRevoked { signer })`, the lowest such signer |
| `no-group-key` | the evidence is a threshold signature, and the set is not an epoch's that has a group key | `EvidenceFailed(NoGroupKey)` |
| `scheme-not-injected` | a signature is in a scheme not injected for its shape -- a threshold signature in its group key's | `EvidenceFailed(SchemeNotInjected { scheme })`, the lowest such scheme |
| `key-not-held` | a signer holds no key in its signature's scheme | `EvidenceFailed(KeyNotHeld { signer })`, the lowest such signer |
| `signature-invalid` | an individual signature does not verify, under its signer's key in its scheme, over the statement | `EvidenceFailed(SignatureInvalid { signer })`, the lowest such signer |
| `aggregate-invalid` | the aggregate does not verify, under its signers' keys in its scheme, over the statement | `EvidenceFailed(AggregateInvalid)` |
| `rule-not-met` | the rule is `AtLeast { signers }`, and fewer signers are behind the evidence | `EvidenceFailed(RuleNotMet { signers })`, the number behind it |
| `named-signer-absent` | the rule is `Named { signer }`, and the evidence does not name it | `EvidenceFailed(NamedSignerAbsent { signer })`, the signer named |
| `threshold-invalid` | the threshold signature does not verify, under the group key, over the statement | `EvidenceFailed(ThresholdInvalid)` |

**Evidence holds** when none of these applies. Under `AnyMember` its rule is then met, the evidence holding a
signature; under `AtLeast { signers }` with `signers` 0 or 1, likewise. **The signers behind it** are every signer the
evidence names, in ascending order -- none, for a threshold signature. **Behind a threshold signature** stand as many
signers as its group key's threshold: `AtLeast { signers }` is met when `signers` is no more than it, and
`RuleNotMet` carries it; `Named` is never met. A threshold signature's rule is asked before it is verified, as its
group key says what it can show.

## 8. `TrustAuthority`

**Carries:** `authority`, an id; `keys`. The protocol's word: an operator's root, trusted from here on.

| row | situation | output |
|---|---|---|
| `repeated-scheme` | `keys` name a scheme more than once | `CommandRejected(RepeatedScheme { scheme })`, the lowest such scheme |
| `authority-already-trusted` | `authority` is trusted | `CommandRejected(AuthorityAlreadyTrusted)` |
| `authority-trusted` | otherwise | `AuthorityTrusted` |

**Trusted:** the authority is trusted, with its keys.

## 9. `FoundEpoch`

**Carries:** `epoch`; `members`, each an id and its keys; from 0.4.0, optionally `group_key`, a scheme, bytes and a
threshold. The protocol's word: the first epoch of a chain.

| row | situation | output |
|---|---|---|
| `no-members` | `members` is empty | `CommandRejected(NoMembers)` |
| `repeated-member` | `members` name a member more than once | `CommandRejected(RepeatedMember { member })`, the lowest such member |
| `repeated-scheme` | a member's keys name a scheme more than once | `CommandRejected(RepeatedScheme { scheme })`, the lowest scheme some member's keys name more than once |
| `already-founded` | an epoch is held | `CommandRejected(AlreadyFounded)` |
| `revoked-member` | a member is revoked | `CommandRejected(RevokedMember { member })`, the lowest such member |
| `epoch-founded` | otherwise | `EpochFounded` |

**Founded:** the epoch is held, with its members, its group key when given, and the certification `Founded`.

## 10. `CertifyEpoch`, and `RecordTranscript`

**Carries:** `epoch`; `members`; from 0.4.0, optionally `group_key`; `warrant`. The statement is the epoch's set (§6):
`epoch`, `members` and the group key when given, so a warrant covers the key it brings.

| row | situation | output |
|---|---|---|
| `no-members` | `members` is empty | `CommandRejected(NoMembers)` |
| `repeated-member` | `members` name a member more than once | `CommandRejected(RepeatedMember { member })`, the lowest such member |
| `repeated-scheme` | a member's keys name a scheme more than once | `CommandRejected(RepeatedScheme { scheme })`, the lowest such scheme |
| `no-signatures` | §7 | `CommandRejected(NoSignatures)` |
| `repeated-signer` | §7 | `CommandRejected(RepeatedSigner { signer })` |
| `epoch-not-next` | the instance is not given ascending epochs, an epoch is held, and `epoch` is not one more than the latest | `CommandRejected(NotTheNextEpoch { latest })`, the latest |
| `epoch-not-above` | from 0.7.0: the instance is given ascending epochs, an epoch is held, and `epoch` is not above the latest | `CommandRejected(NotAboveTheLatest { latest })`, the latest |
| `no-preceding-epoch` | no epoch is held, and the warrant's root is `Chain` | `CommandRejected(NoPrecedingEpoch)` |
| `group-key-contested` | a transcript's group key is held for `epoch`, and `group_key` is another | `CommandRejected(GroupKeyContested)` |
| `revoked-member` | a member is revoked | `CommandRejected(RevokedMember { member })`, the lowest such member |
| `unknown-signer` ... `threshold-invalid` | §7, against the authorities or the latest epoch's members, as the root says | `EvidenceFailed(...)` |
| `epoch-certified` | otherwise | `EpochCertified` |

**The epoch's group key** is `group_key`, or, given none, the group key a transcript holds for `epoch`; the statement
writes it.

**Certified:** the epoch is held, with its members, its group key, and the certification `Certified`, carrying the
warrant's root, its rule and the signers behind the evidence. Under the root `Chain`, the epoch before is the latest, so
the first certified epoch of a chain follows its founding; under `Authority`, the first epoch the books hold may be
certified, at any number. At the top of u64 no epoch follows the latest: a certification is refused as not the next
epoch -- under ascending epochs, as not above the latest. A transcript's group key held for the epoch is no longer
held: the epoch has it; and, from 0.7.0, neither is one held for an epoch below it, which no certification can take
now. Under an epochs bound, the oldest epoch held is forgotten when the epochs held would number more than the bound.

**`RecordTranscript` carries**, from 0.5.0: `epoch`, the epoch the group key is for; `scheme`; `transcript`, the bytes
of a key generation the latest epoch's members ran. The protocol's word: the next epoch's group key, generated.

| row | situation | output |
|---|---|---|
| `epoch-not-next` | the instance is not given ascending epochs, an epoch is held, and `epoch` is not one more than the latest | `CommandRejected(NotTheNextEpoch { latest })`, the latest |
| `epoch-not-above` | from 0.7.0: the instance is given ascending epochs, an epoch is held, and `epoch` is not above the latest | `CommandRejected(NotAboveTheLatest { latest })`, the latest |
| `no-preceding-epoch` | no epoch is held | `CommandRejected(NoPrecedingEpoch)` |
| `transcript-already-recorded` | a transcript's group key is held for `epoch` | `CommandRejected(TranscriptAlreadyRecorded)` |
| `scheme-not-injected` | no key generations are injected for `scheme` | `EvidenceFailed(SchemeNotInjected { scheme })`, `scheme` |
| `key-not-held` | a member of the latest epoch holds no key in `scheme` | `EvidenceFailed(KeyNotHeld { signer })`, the lowest such member |
| `transcript-invalid` | the transcript, given the latest epoch's members' keys in `scheme`, yields no group key | `EvidenceFailed(TranscriptInvalid)` |
| `transcript-recorded` | otherwise | `TranscriptRecorded { group_key }`, the group key it yields, in `scheme` |

**Recorded:** the group key is held for `epoch`, until the epoch's certification takes it.

## 11. `PresentCredential`

**Carries:** `newcomer`, an id; `keys`, the newcomer's; `epoch`, the epoch it is presented in; `warrant`. The
statement is the credential's (§6). Under the root `Chain`, a signer is a sponsor: a member of `epoch` vouching for
the newcomer ([`P1-ADR-AnAdmissionIsRecordedNotGranted`](../docs/ADRs/P1-ADR-AnAdmissionIsRecordedNotGranted.md)).

| row | situation | output |
|---|---|---|
| `repeated-scheme` | `keys` name a scheme more than once | `CommandRejected(RepeatedScheme { scheme })`, the lowest such scheme |
| `no-signatures` | §7 | `CommandRejected(NoSignatures)` |
| `repeated-signer` | §7 | `CommandRejected(RepeatedSigner { signer })` |
| `epoch-not-held` | `epoch` is not held | `CommandRejected(EpochNotHeld)` |
| `revoked-member` | `newcomer` is revoked | `CommandRejected(RevokedMember { member })`, the newcomer |
| `already-a-member` | `newcomer` is a member of `epoch` | `CommandRejected(AlreadyAMember)` |
| `unknown-signer` ... `threshold-invalid` | §7, against the authorities or the members of `epoch`, as the root says | `EvidenceFailed(...)`, **recorded** |
| `newcomer-admitted` | otherwise | `NewcomerAdmitted`, **recorded** |

**Recorded:** an admission is added to the books, after those before it: the newcomer; the epoch; its keys, in
ascending order of scheme; its backing -- the warrant's root, its rule and the signers its evidence names, in
ascending order; and its answer, `Admitted`, or `Refused` carrying the failure. A rejected credential is not
recorded. Under an admissions bound the oldest admission is forgotten as this one is recorded, once they number the
bound (§5); the credential is answered alike.

**An admission makes no one a member.** A newcomer is a member of an epoch when a set founded or certified names it.

## 12. `RevokeMember`

**Carries:** `member`, an id. The protocol's word
([`P1-ADR-ARevocationIsTheProtocolsWord`](../docs/ADRs/P1-ADR-ARevocationIsTheProtocolsWord.md)).

| row | situation | output |
|---|---|---|
| `already-revoked` | `member` is revoked | `CommandRejected(AlreadyRevoked)` |
| `member-revoked` | otherwise | `MemberRevoked` |

**Revoked:** the member is revoked, in every epoch, from here on. Any id may be revoked, a member of an epoch or
not. No epoch's record changes.

## 13. `VerifyClaim`, `VerifyAuthorityClaim`, `ShowEquivocations`, `CombineShares` and `CheckDecryptionShares`

**`VerifyClaim` carries:** `epoch`; `claim`, a kind, a digest and optionally a slot -- where in the protocol's run it
was made, a height and a round, a view; `rule`; `evidence`. The statement is the claim's (§6). padrino never interprets
the kind, the digest or the slot ([`P1-ADR-AClaimIsAKindAndADigest`](../docs/ADRs/P1-ADR-AClaimIsAKindAndADigest.md)).

| row | situation | output |
|---|---|---|
| `no-signatures` | §7 | `CommandRejected(NoSignatures)` |
| `repeated-signer` | §7 | `CommandRejected(RepeatedSigner { signer })` |
| `epoch-not-held` | `epoch` is not held | `CommandRejected(EpochNotHeld)` |
| `unknown-signer` ... `threshold-invalid` | §7, against the members of `epoch` | `EvidenceFailed(...)` |
| `claim-held` | otherwise | `ClaimHeld { signers }`, the signers behind the evidence -- none for a threshold signature |

**Kept:** a claim held is added to the verified claims (§5), when the instance has a retention and they hold none of
the same epoch, claim and signers. Nothing else changes but the receipt number.

**A claim's evidence seen twice is verified once.** Evidence identical, signature for signature, to the evidence a claim
kept was held on -- the same epoch, the same claim -- need not be verified again: its signatures verified, and the
`signature-invalid`, `aggregate-invalid` and `threshold-invalid` rows cannot apply to it. Every other row still does.
The answer is the same either way; only the capabilities are spared.

**`VerifyAuthorityClaim` carries**, from 0.7.0: `claim`; `rule`; `evidence`. The statement is the claim's (§6), as
`VerifyClaim`'s is: the word of an authority -- an operator removing a member, rotating its key -- on a claim no epoch's
members make ([`P1-ADR-TwoTrustRootsInOneDeployment`](../docs/ADRs/P1-ADR-TwoTrustRootsInOneDeployment.md)).

| row | situation | output |
|---|---|---|
| `no-signatures` | §7 | `CommandRejected(NoSignatures)` |
| `repeated-signer` | §7 | `CommandRejected(RepeatedSigner { signer })` |
| `unknown-signer` ... `named-signer-absent` | §7, against the authorities | `EvidenceFailed(...)` |
| `authority-claim-held` | otherwise | `ClaimHeld { signers }`, the signers behind the evidence |

The authorities are no epoch's, so a revoked member is no reason to fail, and a threshold signature fails as
`NoGroupKey`: they have none. **Nothing changes** but the receipt number: an authority's claim is not kept among the
verified claims, which are each an epoch's.

**`ShowEquivocations` carries:** `kind`; `slot`. It asks the verified claims kept, and **changes nothing** but the
receipt number.

| row | situation | output |
|---|---|---|
| `equivocations-shown` | always | `EquivocationsShown { equivocations }` |

**An equivocation** is a signer behind two or more claims kept of that kind and slot whose digests differ, in any
epochs: the signer, and those digests, each once, in ascending order of their bytes. They are listed in ascending
order of signer; with no retention, or no such signer, the list is empty. A claim with no slot is never compared.
What an equivocation means, and what to do with the signer, are the protocol's.

**`CombineShares` carries**, from 0.4.0: `epoch`; `claim`; `shares`, each a signer and the bytes of its share of a
signature over the claim's statement, in the scheme of the epoch's group key. **Changes nothing** but the receipt
number.

| row | situation | output |
|---|---|---|
| `no-signatures` | `shares` is empty | `CommandRejected(NoSignatures)` |
| `repeated-signer` | `shares` name a signer more than once | `CommandRejected(RepeatedSigner { signer })`, the lowest such signer |
| `epoch-not-held` | `epoch` is not held | `CommandRejected(EpochNotHeld)` |
| `unknown-signer` | a signer is not a member of `epoch` | `EvidenceFailed(UnknownSigner { signer })`, the lowest such signer |
| `signer-revoked` | a signer is revoked | `EvidenceFailed(SignerRevoked { signer })`, the lowest such signer |
| `no-group-key` | `epoch` has no group key | `EvidenceFailed(NoGroupKey)` |
| `scheme-not-injected` | no threshold signatures are injected for the group key's scheme | `EvidenceFailed(SchemeNotInjected { scheme })`, that scheme |
| `key-not-held` | a signer holds no key in the group key's scheme | `EvidenceFailed(KeyNotHeld { signer })`, the lowest such signer |
| `signature-invalid` | a share does not verify, under its signer's key in that scheme, over the claim's statement | `EvidenceFailed(SignatureInvalid { signer })`, the lowest such signer |
| `rule-not-met` | the shares are fewer than the group key's threshold | `EvidenceFailed(RuleNotMet { signers })`, their number |
| `shares-combined` | otherwise | `SharesCombined { signature }`, the threshold signature the shares combine to |

The signature is the capability's combination of shares each verified; whoever presents it as `Threshold` evidence has
it checked there.

**The common coin**, from 0.5.0, is a threshold signature over a claim the protocol names -- its kind the coin's, its
digest the round's -- its shares combined by `CombineShares` as any claim's. What value the coin takes from the
signature is the protocol's.

**`CheckDecryptionShares` carries**, from 0.5.0: `epoch`; `ciphertext`, bytes encrypted to the epoch's group key;
`shares`, each a signer and the bytes of its decryption share, in the group key's scheme. **Changes nothing** but the
receipt number; padrino never decrypts.

| row | situation | output |
|---|---|---|
| `no-signatures` | `shares` is empty | `CommandRejected(NoSignatures)` |
| `repeated-signer` | `shares` name a signer more than once | `CommandRejected(RepeatedSigner { signer })`, the lowest such signer |
| `epoch-not-held` | `epoch` is not held | `CommandRejected(EpochNotHeld)` |
| `unknown-signer` | a signer is not a member of `epoch` | `EvidenceFailed(UnknownSigner { signer })`, the lowest such signer |
| `signer-revoked` | a signer is revoked | `EvidenceFailed(SignerRevoked { signer })`, the lowest such signer |
| `no-group-key` | `epoch` has no group key | `EvidenceFailed(NoGroupKey)` |
| `scheme-not-injected` | no decryption shares are injected for the group key's scheme | `EvidenceFailed(SchemeNotInjected { scheme })`, that scheme |
| `key-not-held` | a signer holds no key in the group key's scheme | `EvidenceFailed(KeyNotHeld { signer })`, the lowest such signer |
| `signature-invalid` | a share does not verify, under its signer's key in that scheme, over the ciphertext | `EvidenceFailed(SignatureInvalid { signer })`, the lowest such signer |
| `rule-not-met` | the shares are fewer than the group key's threshold | `EvidenceFailed(RuleNotMet { signers })`, their number |
| `decryption-shares-checked` | otherwise | `DecryptionSharesChecked { signers }`, the signers, ascending |

## 14. `ShowEpoch`

**Carries:** `epoch`. **Changes nothing** but the receipt number.

| row | situation | output |
|---|---|---|
| `epoch-not-held` | `epoch` is not held | `CommandRejected(EpochNotHeld)` |
| `epoch-shown` | otherwise | `EpochShown { record }`, the epoch's record |

## 15. `ShowBooks`, the checkpoint

**Carries nothing. Changes nothing** but the receipt number.

| row | situation | output |
|---|---|---|
| `books-shown` | always | `BooksShown { checkpoint }` |

**The checkpoint** is the instance id, the authorities, every epoch's record, every admission held, the members
revoked, each in canonical order, from 0.6.0 the admissions bound when the instance is given one, from 0.7.0 whether
its epochs ascend, when they do, and the epochs bound when it is given one, the verified claims
with their retention when it has one, from 0.5.0 the transcripts' group keys when any is held, each with its epoch,
ascending, and the next receipt's number. It describes the state after its own call: its next receipt number is one
more than the number of the receipt that carries it.

## 16. Not yet

Each later version only adds ([`P1-ADR-EverySliceOnlyAdds`](../docs/ADRs/P1-ADR-EverySliceOnlyAdds.md)).

- **When a protocol asks:** restoring from a checkpoint; a revocation's warrant; ceasing to trust an authority.

## 17. Conformance

**The toy scheme.** A key is any bytes. The signature of a statement under a key is the key's bytes followed by the
statement's bytes; a signature verifies under a key over a statement exactly when it is that signature
([`P1-ADR-ConformanceOnAToyScheme`](../docs/ADRs/P1-ADR-ConformanceOnAToyScheme.md)). It is no cryptography: anyone can
forge it, and it is injected only where conformance is the point. From 0.4.0: an aggregate over several keys is the
toy signatures of the statement under each key, in ascending order of their signers, one after another; a threshold
signature under a group key is the group key's bytes followed by the statement's; a share under a member's key is the
member's toy signature; and shares combine, whoever made them, to the threshold signature of the statement under the
group key. From 0.5.0: a transcript, given members' keys, is those keys one after another, in ascending order of their
members, then the group key's bytes, as bytes, then its threshold, as a u64 -- yielding that key and threshold, and
none if it is anything else; and a decryption share under a member's key over a ciphertext is the key's bytes followed
by the ciphertext's. The toy scheme is injected for every shape.

**A vector is an origin, steps, and a final state.** The origin is fresh, with an instance id and, from 0.3.0, a
retention when the vector keeps verified claims, from 0.6.0 an admissions bound when it bounds the admissions, and
from 0.7.0 ascending epochs when its epochs ascend and an epochs bound when it bounds the epochs. Its
instance is injected with the toy scheme for schemes 1 and 2, and no other. Each step is a command and the receipt it
must be answered with. The final state is the checkpoint a `ShowBooks` issued after the last step must answer.

**Each vector names the rows of the matrix it exercises.** Every vector is valid against the schema's `vector`, the
matrix against its `matrix`, and [`released.json`](released.json) against its `released`. Every row of the matrix
is exercised by at least one vector.

**Released vectors are kept.** `released.json` lists every vector of every released version by its file's name, the
version that released it and the SHA-256 digest of its bytes. A listed vector is never edited. One a later version
finds defective is withdrawn: `released.json` marks it with the version that withdrew it, and its bytes move,
unchanged, to `withdrawn/`, where no implementation is held to it.

**An implementation conforms** when, created from each vector's origin and given each step's command in turn:
1. injected with the toy scheme for every shape but batches, and again with batches as well, with an
   observer that does nothing, it answers each step with the step's receipt, and the closing `ShowBooks` with the
   final state;
2. created with an observer that keeps what it is told, it has reported each call with the receipt it answered, in
   order, and nothing else.
