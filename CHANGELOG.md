# Changelog

The crate's versions. The specification in [`spec/`](spec/SPEC.md) is versioned on its own; each release names the
version it conforms to. The first release with an API is 0.2.0: 0.1.0 on crates.io is the name's placeholder.

## [Unreleased]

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
