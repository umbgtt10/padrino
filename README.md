# padrino

**A `no_std`, zero-`unsafe`, protocol-independent credentials bookkeeper that verifies, never signs, and holds no
secrets. Nobody gets in without someone vouching for them.**

Every distributed protocol is asked to trust something it cannot see: a server asking to join, a validator's
certificate, the signers behind a quorum certificate. Each protocol checks those inline, welded to one cryptographic
scheme, tested only through the protocol, and written again by the next one. The bugs it hides -- a signer outside
the set let in, a revoked key still trusted, a certificate checked over bytes nobody signed -- surface exactly when
someone is trying to get in who should not.

`padrino` takes the checking out: a **formally specified registry, every line of it covered by the specification's
vectors**, that keeps the books on who may join and on whose word, and checks every claim against the evidence it
carries -- deciding nothing else. In Italian a *padrino* is both the family's godfather and the sponsor who vouches for
you at a baptism: `padrino` takes both ways in, an operator's authority and a chain in which each epoch's members vouch
for the next.

**Six slices are built** (0.7.0): credentials, for crash-tolerant protocols; quorums, for IBFT;
aggregates, for HotStuff; shares, for HoneyBadger BFT; an admissions bound, for a crash-tolerant protocol admitting
newcomers by credential; and epochs a protocol numbers as it runs, with an epochs bound and a claim on the authorities'
word, for IBFT's keys by certificate -- conformant to version 0.7.0 of the specification in
[`spec/`](spec/SPEC.md). Version 0.7.0 is on [crates.io](https://crates.io/crates/padrino).

---

## What padrino does

`padrino` keeps the books on credentials:

- **epochs**: each a signer set, founded, or certified by a warrant -- an operator's authority, or the epoch before;
- **admissions**: each credential a newcomer presented, and its answer, kept under a bound the deployment states, if
  any, so a flood of forged credentials cannot grow the book without end;
- **revocations**: each member no longer trusted, in any epoch;
- **verified claims**: each claim held, kept under a retention the deployment states, so a certificate seen twice is
  checked once and a signer who signed two digests in one slot is found;
- **transcripts**: the group key a key generation yielded, held for the next epoch until its certification takes it.

And it answers one question for any protocol: **does this claim hold, given this evidence, against this epoch's
signers, by this rule?** A claim is a kind, a digest and optionally a slot, opaque; a rule is any member, a quorum of
signers, or one signer named. Every signature covers a statement `padrino`
writes itself, so no signature over other bytes ever counts.

It does exactly this. Nothing more.

It **verifies and never signs**: keys stay with the node, or in a board's secure element. It names no
cryptographic scheme: the deployment injects the capabilities it can afford, and which scheme, from which crate, is
the implementer's choice. What a held claim means, and what to do with a node whose evidence fails, are the
protocol's. `padrino` owns the books.

---

## Why padrino?

- **Deterministic** — every output is a function of the command, the books it meets and the capabilities injected.
  The same calls always give the same receipts.
- **Specified** — a normative, language-independent specification: prose, a JSON Schema, a decision table of 40
  rows and 244 conformance vectors. The crate is one implementation; an independent model of the specification is
  another.
- **Verifiable** — every command in every situation is checked against the model over small sets of members, keys and
  evidence, and the invariants after every call over random sequences. Every line, region and function of the crate and
  of its model is covered, by every tier and by the conformance vectors alone, and every row of the decision table is
  exercised by a vector.
- **Crypto-agnostic** — every capability is a trait, from single signatures to decryption shares; a scheme is a
  number `padrino` never interprets. Evidence in a scheme nothing injected fails; it is never guessed at.
- **Embeddable** — `no_std + alloc`, zero `unsafe`, built for `thumbv7em-none-eabihf` as for a server.
- **Observable** — every call reaches a trait-based `Observer`, once, with its receipt: a command that took effect,
  a refused one, a failed one, a query.
- **Replayable** — every receipt is numbered by `padrino`, one more than the last. A log rebuilds the books receipt
  by receipt, and a gap in the numbers proves a line lost.
- **Protocol-independent** — its vocabulary is no protocol's: epoch, member, authority, warrant, claim, evidence,
  rule. No term, height, view, leader, quorum or certificate appears in its types.

---

## How it works

### A registry, not a state machine

`padrino` has no states. Every answer is a function of the command and the books it names: the epochs it holds,
the authorities it trusts, the members it has revoked. It is tested by a decision table and invariants, not by
transition coverage.

### Commands and outputs

Thirteen commands, one entry point, `process(command) -> receipt`:

| Command | Answered with | Meaning |
|---|---|---|
| `TrustAuthority { authority, keys }` | `AuthorityTrusted` | Trust an operator's root, from here on |
| `FoundEpoch { epoch, members, group_key }` | `EpochFounded` | The first epoch of a chain, with its group key if any |
| `CertifyEpoch { epoch, members, group_key, warrant }` | `EpochCertified`, or `EvidenceFailed(failure)` | The next epoch, warranted by the authorities or by the epoch before |
| `PresentCredential { newcomer, keys, epoch, warrant }` | `NewcomerAdmitted`, or `EvidenceFailed(failure)` -- either recorded | A newcomer's credential, checked and answered |
| `RevokeMember { member }` | `MemberRevoked` | No longer trusted, in any epoch |
| `VerifyClaim { epoch, claim, rule, evidence }` | `ClaimHeld { signers }`, or `EvidenceFailed(failure)` | Whether a claim holds against the epoch's members |
| `VerifyAuthorityClaim { claim, rule, evidence }` | `ClaimHeld { signers }`, or `EvidenceFailed(failure)` | Whether a claim holds on the authorities' word |
| `ShowEpoch { epoch }` | `EpochShown { record }` | One epoch's record |
| `CombineShares { epoch, claim, shares }` | `SharesCombined { signature }`, or `EvidenceFailed(failure)` | Members' shares checked and combined to a threshold signature under the epoch's group key |
| `RecordTranscript { epoch, scheme, transcript }` | `TranscriptRecorded { group_key }`, or `EvidenceFailed(failure)` | A key generation the latest epoch's members ran, its group key held for the next epoch |
| `CheckDecryptionShares { epoch, ciphertext, shares }` | `DecryptionSharesChecked { signers }`, or `EvidenceFailed(failure)` | Members' decryption shares of a ciphertext checked under the epoch's group key |
| `ShowEquivocations { kind, slot }` | `EquivocationsShown { equivocations }` | Each signer behind two digests of one kind and slot among the claims kept |
| `ShowBooks` | `BooksShown { checkpoint }` | The checkpoint: the whole books |

A command that cannot be asked is `CommandRejected(rejection)`, one of fifteen, and changes nothing. `padrino`
never panics on a command and never returns an opaque error.

### Two trust roots

A warrant names its **root**: `Authority`, checked against the authorities the instance trusts, or `Chain`, checked
against an epoch's members -- for a certification the epoch before it, for a credential the epoch it is presented
in. Both may serve one deployment: an authority for identity, the chain for admission.

### Evidence

Evidence is signatures, each a signer, a scheme and bytes. It is checked whole, in the matrix's order: a signer
outside the set, a revoked signer, a scheme not injected, a key not held, a signature that does not verify -- the
first fault failing it, naming the lowest signer or scheme at fault. Evidence with one bad signature among good ones
fails. Then the rule: `AnyMember`; `AtLeast { signers }`, a quorum, failing with the number behind the evidence; or
`Named { signer }`, failing when the evidence does not name it. Evidence holding answers the signers behind it.

Evidence comes in three shapes: individual signatures; an `Aggregate`, one signature over its signers' keys in one
scheme; and a `Threshold` signature, under the group key of the epoch the set is. A threshold signature names no
signer: behind it stand as many as its key's threshold, so a quorum up to that is met and a named signer never is.

### Group keys and shares

An epoch may be founded or certified with a group key -- a scheme, bytes and a threshold -- written into its set's
statement, so the warrant that certifies the epoch covers the key it brings. `CombineShares` checks each member's
share of a claim under its key in the group key's scheme and, given as many as the threshold, has the capability
combine them into the threshold signature, which the protocol may then present as `Threshold` evidence. Combining
changes nothing. The common coin is one such signature, over a claim the protocol names for the round; what value
the coin takes from it is the protocol's.

### Transcripts and decryption shares

When an epoch's members run a key generation for the next, `RecordTranscript` hands `padrino` its transcript: the
key generations capability, given their keys, yields the group key and its threshold, or the transcript fails. The
key is held until the next epoch's certification takes it -- written into the set's statement when the warrant
brings none, the certification refused when it brings another. `CheckDecryptionShares` checks each member's share
of a ciphertext under its key in the group key's scheme, as many as the threshold, and answers the signers.
`padrino` never decrypts: combining the shares into the plaintext is the protocol's cryptography.

### Quorums, slots and the verified claims

A warrant or a claim may ask a quorum, so an epoch's change is certified by enough of the epoch before. A claim may
carry a slot -- a height and a round, a view -- written into its statement. Given a retention, an instance keeps
every claim held, once, the oldest forgotten past the retention: evidence seen again is not verified again, and
`ShowEquivocations` names each signer behind two different digests of one kind in one slot. What an equivocation
means is the protocol's.

### Capabilities

A deployment injects `SingleSignatures` and `SignatureBatches`, `AggregateSignatures`, `ThresholdSignatures`,
`KeyGenerations` and `DecryptionShares`, each for the scheme its adapter says it verifies, and only those it needs.
`padrino` checks a scheme's signatures as one batch when batches are injected for it, one by one otherwise, and the
answer is the same however they are checked. A signature nothing answers for fails.

### Admission, recorded

A credential is answered and recorded, admitted or refused with its failure. An admission makes no one a member: a
newcomer is a member of an epoch when a set founded or certified names it. When to certify that set is the
protocol's.

Anyone can present a credential, and a forged one is recorded too, so a deployment open to newcomers it cannot vouch
for gives its instance an admissions bound, `admissions_bound` beside the retention: the most admissions kept, the
oldest forgotten as the next is recorded, none at all under a bound of 0. Every credential is still answered alike;
only the record of the oldest goes, and the checkpoint shows the bound beside the admissions. Without one, every
admission is kept.

### Crash and restart

A restarted node creates a fresh instance under a new incarnation, its books empty, and replays the chain it is
sent. Every epoch is checked as it was the first time, so a node that restarts can lag and never hold a set the
chain did not certify.

### What each protocol calls

Raft and IBFT run on padrino; HotStuff and HoneyBadger BFT are in view. The table is what each of the four calls,
or would call.

| Protocol | What it calls |
|---|---|
| Raft | `TrustAuthority` and `FoundEpoch`; `CertifyEpoch` as its configuration changes; `PresentCredential` for a server asking to join, under an admissions bound; `RevokeMember`; `ShowEpoch` for the keys behind a transport |
| IBFT | `VerifyClaim` with `AtLeast` and a slot -- its height and round -- for every certificate; `CertifyEpoch` under the chain with `AtLeast` for a change of the validator set, its epochs ascending by the height each set is in force from, under an epochs bound; `PresentCredential` for a newcomer; `VerifyAuthorityClaim` for an operator's removal or rotation; `RevokeMember`; `ShowEquivocations` |
| HotStuff | `VerifyClaim` with `Aggregate` or `Threshold` evidence for its quorum certificates; `CombineShares` for votes combined into one |
| HoneyBadger BFT | `RecordTranscript`, then `CertifyEpoch` taking its group key; `CombineShares` for the common coin; `CheckDecryptionShares` |

**A removed validator's old blocks.** padrino refuses a revoked member's signature in every epoch, yet a node new to
an IBFT chain still checks the blocks that member sealed before its removal. It can because IBFT asks in order. A node
checks only blocks above its own head, each certificate against the set in force at that height, and a range of blocks
it imports stops at the first block carrying a set change. The books revoke a member only when its removal is entered: as its
block commits or is imported, at a restart for the removals on disk, and on landing a snapshot once the walk has
checked every certificate. Every seal of the member a node needs is checked before the revocation, and none checked
after it can count, since the member is in no later set. padrino's strict reading costs nothing here: each block
stood on a quorum, at least f+1 of it honest.

---

## Quick start

```toml
[dependencies]
padrino = "0.7"
```

```rust
use padrino::command::Command;
use padrino::failure::Failure;
use padrino::fresh::Fresh;
use padrino::instance_id::InstanceId;
use padrino::key::Key;
use padrino::member::Member;
use padrino::no_op_observer::NoOpObserver;
use padrino::origin::Origin;
use padrino::output::Output;
use padrino::padrino::Padrino;
use padrino::traits::single_signatures::SingleSignatures;
use padrino::verification::capabilities::Capabilities;
use padrino::verification::statement::Statement;
use padrino::warrants::claim::Claim;
use padrino::warrants::evidence::Evidence;
use padrino::warrants::root::Root;
use padrino::warrants::rule::Rule;
use padrino::warrants::signature::Signature;
use padrino::warrants::warrant::Warrant;

// Your adapter: a real scheme's verification, for the scheme number you give
// it. This stand-in's signature is the key followed by the statement -- anyone
// can forge it, so never deploy it.
struct StandIn;

impl SingleSignatures for StandIn {
    fn scheme(&self) -> u64 {
        1
    }

    fn verifies(&self, key: &[u8], statement: &[u8], signature: &[u8]) -> bool {
        signature == [key, statement].concat()
    }
}

let member = |id: u8| Member { id: u64::from(id), keys: vec![Key { scheme: 1, bytes: vec![id] }] };
let signed = |signer: u8, statement: &[u8]| Evidence::Individual {
    signatures: vec![Signature { signer: u64::from(signer), scheme: 1, bytes: [&[signer], statement].concat() }],
};

let mut padrino = Padrino::new(
    Origin::Fresh(Fresh {
        instance: InstanceId { node: 1, incarnation: 1 },
        retention: None,
        admissions_bound: None,
        ascending_epochs: false,
        epochs_bound: None,
    }),
    Capabilities {
        singles: vec![Box::new(StandIn)],
        batches: vec![],
        aggregates: vec![],
        thresholds: vec![],
        generations: vec![],
        decryptions: vec![],
    },
    Box::new(NoOpObserver),
);

// Epoch 1 founded; epoch 2 certified by a member of epoch 1, over the set's statement.
let _ = padrino.process(Command::FoundEpoch { epoch: 1, members: vec![member(1), member(2)], group_key: None });
let members = vec![member(2), member(3)];
let warrant = Warrant {
    root: Root::Chain,
    rule: Rule::AnyMember,
    evidence: signed(1, &Statement::epoch_set(2, &members, None)),
};
let receipt = padrino.process(Command::CertifyEpoch { epoch: 2, members, group_key: None, warrant });
assert_eq!(receipt.output, Output::EpochCertified);

// A claim signed by a member of epoch 2 holds, and names its signers.
let claim = Claim { kind: 7, digest: vec![0xab; 32], slot: None };
let evidence = signed(3, &Statement::claim(&claim));
let receipt = padrino.process(Command::VerifyClaim { epoch: 2, claim: claim.clone(), rule: Rule::AnyMember, evidence });
assert_eq!(receipt.output, Output::ClaimHeld { signers: vec![3] });

// Signed by a member of epoch 1 only, it fails, naming the signer.
let evidence = signed(1, &Statement::claim(&claim));
let receipt = padrino.process(Command::VerifyClaim { epoch: 2, claim, rule: Rule::AnyMember, evidence });
assert_eq!(receipt.output, Output::EvidenceFailed(Failure::UnknownSigner { signer: 1 }));
```

The caller owns the protocol and the cryptography. `padrino` owns the books.

---

## Validation

| Package | What it tests | Tests |
|---|---|---|
| [`spec/`](./spec/SPEC.md) | The normative specification: a decision table of 40 rows and 244 conformance vectors, each receipt written by hand | — |
| `crates/spec-model/` | The specification's independent model: its decision table read and interpreted, depending on nothing of the crate | 147 |
| `crates/core/` unit tests | Each type and each row in isolation, and the front page's and the README's examples | 153 |
| `validation/toy-scheme/` | The specification's toy scheme, for every shape, as the capabilities every tier injects | 12 |
| `validation/ladder/` | Conformance of the model and of the crate, with single signatures and with batches; every command in every situation over small sets, against the model; properties over random sequences, bounded admissions among them; logs replayed | 39 |
| `validation/core-validation/` | A seeded cluster simulation: a chain of certifications, single or by a quorum, honest and forged, lost, duplicated and reordered, nodes restarting fresh, agreement and validity checked across them | 15 |
| `validation/memory/` | A counting allocator: the books holding what their records need, nothing for refusals and queries, no more claims than the retention, no more admissions than their bound under a flood of forged credentials, nothing after a drop, eight bytes a member revoked | 14 |

---

## Project status

| Metric | Value |
|---|---|
| Core productive LOC | ~1,700 |
| Specification | [`spec/`](./spec/SPEC.md) 0.7.0 — its independent model and the crate answer all 244 vectors as written |
| Total tests | 380 |
| Code coverage (productive) | 100%, over every tier and over the conformance tier alone |
| Crappy functions (CRAP score) | 0 |
| Unsafe code | 0 — enforced by `#![forbid(unsafe_code)]` |
| `no_std` | Verified on `thumbv7em-none-eabihf`, the crate and its model |
| Published | [crates.io](https://crates.io/crates/padrino) 0.7.0 |

---

## Design principles

- **Verifies, never signs** — key custody stays outside `padrino`.
- **Cryptography by capability** — traits, injected; the scheme, its crate and its licence are the implementer's.
- **A registry, not a state machine** — every answer is a function of the command and the books it names.
- **The specification is normative** — the crate is a reference implementation; where they disagree, the
  specification is right.
- **One entry point, one output** — every call is a command, every command answered by one receipt.
- **Observer, not logger** — the `Observer` receives every call with its receipt. Wire it to anything.
- **The log is the record** — numbered receipts rebuild the books; the checkpoint is a query.
- **Every signer set belongs to an epoch** — consecutive, never changed once held.
- **Evidence holds wholly or not at all** — one bad signature fails it, naming the first fault.
- **Batches answer as singles** — however a scheme is checked, the answer is the same.
- **Verifying and recording are one step** — synchronous, never interrupted.
- **A certificate seen twice is checked once** — the verified claims spare the capabilities, never change an answer.
- **One struct per file**, and **no `&mut` parameters** — prefer return values over in-place mutation.

Each principle is recorded as an Architecture Decision Record — twenty-five, in [docs/ADRs/](./docs/ADRs/README.md).

---

## Non-goals

`padrino` deliberately does not:

- Sign anything, or hold a private key
- Choose, wire in or ship a cryptographic scheme
- Run a key generation, or encrypt and decrypt
- Decide what a held claim means, or a failed node's fate
- Interpret a claim's kind or digest
- Time anything, or own a clock
- Store anything durably — a restart begins with fresh books
- Know any protocol — protocols build on top of `padrino`, through one integration point each

---

## Quality gates

```sh
just stage1   # format, clippy, the no_std check and the tests
just stage2   # house rules, duplication, CRAP, coverage, mirrored tests, file risk, dependencies
```

Both gates must pass before any commit lands. Stage 2's gates are
[`serge4rust`](https://github.com/umbgtt10/serge4rust)'s, the house's quality gates as a library; `xtask/src/main.rs`
holds only which of them run, in what order, and with what settings, and takes serge4rust from crates.io. They
drive these tools, each installed once from crates.io:

| Tool | Used by | Install |
|---|---|---|
| [`just`](https://crates.io/crates/just) | Runs the two stages | `cargo install just` |
| [`cargo-stern4rust`](https://crates.io/crates/cargo-stern4rust) | Stage 2 checks the house coding rules in every package | `cargo install cargo-stern4rust` |
| [`cargo-grout4rust`](https://crates.io/crates/cargo-grout4rust) | Stage 2 checks the house design rules in every package | `cargo install cargo-grout4rust` |
| [`cargo-shuck4rust`](https://crates.io/crates/cargo-shuck4rust) | Stage 2 checks the house test rules in every package | `cargo install cargo-shuck4rust` |
| [`cargo-dry4rust`](https://crates.io/crates/cargo-dry4rust) | Stage 2 refuses duplicated code in `crates/` | `cargo install cargo-dry4rust` |
| [`cargo-crap4rust`](https://crates.io/crates/cargo-crap4rust) | Stage 2 scores CRAP (Change Risk Anti-Patterns) complexity over `crates/` | `cargo install cargo-crap4rust` |
| [`cargo-llvm-cov`](https://crates.io/crates/cargo-llvm-cov) | Stage 2 requires every line, region and function of `crates/` covered, by every tier and by conformance alone | `cargo install cargo-llvm-cov` |
| [`cargo-twin4rust`](https://crates.io/crates/cargo-twin4rust) | Stage 2 requires a mirrored test file for every source file | `cargo install cargo-twin4rust` |
| [`cargo-iceberg4rust`](https://crates.io/crates/cargo-iceberg4rust) | Stage 2 bounds each file's private implementation risk | `cargo install cargo-iceberg4rust` |
| [`cargo-deny`](https://crates.io/crates/cargo-deny) | Stage 2 checks advisories, licences and sources | `cargo install --locked cargo-deny` |
| [`cargo-grip4rust`](https://crates.io/crates/cargo-grip4rust) | The commit hook writes each commit's grip into its message | `cargo install cargo-grip4rust` |
| [`cargo-braintax4rust`](https://crates.io/crates/cargo-braintax4rust) | The commit hook writes each commit's braintax into its message | `cargo install cargo-braintax4rust` |
| [`cargo-ripe4rust`](https://crates.io/crates/cargo-ripe4rust) | `just ripe` plans the upgrades the workspace could take, judged against the two stages; it applies nothing | `cargo install cargo-ripe4rust` |

Every commit message carries the library's grip and braintax, written in by `.githooks/commit-msg`; a scoring that
fails stops the commit. Git runs a repository's own hooks only where a clone asks it to: run `just hooks` once a
clone, on each machine.

---

## Roadmap

`padrino` is built in additive slices, each a release, each answering every vector of the ones before it unchanged,
each for the protocol that needs it:

- **0.2.0, credentials** — released: epochs from either root, admission, revocation, single signatures and batches;
  for a crash-tolerant protocol.
- **0.3.0, quorums** — released: the rules `AtLeast` and `Named`, epoch changes certified by a quorum, a claim's
  slot, the verified claims' book and the equivocation query; for IBFT.
- **0.4.0, aggregates** — released: aggregate and threshold signatures, shares checked and combined, an epoch's
  group key; for HotStuff.
- **0.5.0, shares** — released: the common coin's shares, key-generation transcripts, decryption shares; for
  HoneyBadger BFT.
- **0.6.0, an admissions bound** — released: an optional bound on the admissions book, the oldest admission forgotten
  past it; for a crash-tolerant protocol admitting self-joining servers by credential.
- **0.6.1, smaller** — released: every sort through one, so a board's flash no longer pays a stable sort per kind of
  entry, and a held claim's record made only for books that keep one.
- **0.6.2, smaller still** — released: no B-tree left, the members revoked and the equivocation query's digests in
  lists.
- **0.7.0, epochs a protocol numbers** — released: an instance's epochs ascending with gaps, the epoch before a certified
  one the latest held; an epochs bound, the oldest forgotten, the latest never; and a claim on the authorities' word,
  `VerifyAuthorityClaim`; for IBFT, whose epochs are the heights its validator sets are in force from.

Nothing more is built ahead of need. When a protocol asks: restoring an instance from a checkpoint, a new origin; a
revocation warranted by the authority or the chain; ceasing to trust an authority; a member id of the caller's own
type; a standard certificate format for a transport. Every release only adds
([P1-ADR-EverySliceOnlyAdds](./docs/ADRs/P1-ADR-EverySliceOnlyAdds.md)); the order the slices were built in is the
retired [implementation plan](./docs/history/%5BIMPLEMENTED%5D%20IMPLEMENTATION-PLAN.md), and the design is
[DESIGN.md](./docs/DESIGN.md).

---

## Workspace

The workspace is laid out by role: [`spec/`](./spec/SPEC.md) holds the normative specification, `crates/` the
library, `validation/` everything that checks it, and `xtask/` the gates.

| Package | Role |
|---|---|
| `crates/core/` | The registry: `padrino`, the crate on crates.io |
| `crates/spec-model/` | The specification's independent model, `no_std` |
| `validation/toy-scheme/` | The specification's toy scheme, as capabilities, for the tiers below |
| `validation/ladder/` | Conformance, the exhaustive matrix, property and replay tiers |
| `validation/core-validation/` | The seeded cluster simulation |
| `validation/memory/` | The memory tier, a counting allocator in a binary of its own |
| `xtask/` | The gates, taken from [`serge4rust`](https://github.com/umbgtt10/serge4rust): `cargo xtask stage2` and the commit scores |

---

## Siblings

`faction`, `beggar`, `padrino` and `cartel` are four bookkeepers a consensus protocol orchestrates, none aware of the
others. The protocol sits in the middle and translates for each at one integration point:

```text
                  +--------------------------------+
   faction   <----+                                +---->   beggar
   membership     |     the consensus protocol     |        recovery
                  |     one integration point      |
   padrino   <----+     for each bookkeeper        +---->   cartel
   credentials    |                                |        consensus
                  +--------------------------------+
```

| Bookkeeper | Keeps | A call the protocol makes |
|---|---|---|
| [`faction`](https://crates.io/crates/faction) | Membership: whether the cluster is ready, who joins and leaves, who still answers | `ReadyObserved { peer_id, epoch }` -- a peer signalled readiness |
| [`beggar`](https://crates.io/crates/beggar) | Recovery: which chunks of a transfer have moved, at both ends | `ReceiveRecoveryPartial { session_id, first, last, sender, receiver }` -- a run of chunks arrived |
| [`padrino`](https://crates.io/crates/padrino) | Credentials: who may join and on whose word, every claim checked against its evidence | `VerifyClaim { epoch, claim, rule, evidence }` -- does this claim hold? |
| [`cartel`](https://crates.io/crates/cartel) | Consensus: who voted for what, and when a threshold is reached | `CastVote { ballot, member, choice }` -- count a member's vote |

All are `no_std`, protocol-independent and specified, each with one entry point and an observer. Raft and IBFT
run on all four. Watch them run in the browser at [raft.umbertogotti.dev](https://raft.umbertogotti.dev) and
[ibft.umbertogotti.dev](https://ibft.umbertogotti.dev), and read about it in
[The Ignorant Protocol](https://www.umbertogotti.dev/2026/11/the-ignorant-protocol.html).

---

## License

MIT. See [LICENSE](./LICENSE).

---

## Links

- [SPEC.md](./spec/SPEC.md) — the normative specification: data model, decision table, prose and conformance vectors
- [DESIGN.md](./docs/DESIGN.md) — the design: the one question, the vocabulary, the commands, the four targets
- [ADRs](./docs/ADRs/README.md) — architecture decision records: the design rationale, one decision per file
- [The implementation plan](./docs/history/%5BIMPLEMENTED%5D%20IMPLEMENTATION-PLAN.md) — retired 2026-12-06, every slice built: the order padrino was built in
- [INVENTORY.md](./docs/INVENTORY.md) — every credential the protocols in view keep, and whose each becomes
- [CHANGELOG.md](./CHANGELOG.md) — version history
