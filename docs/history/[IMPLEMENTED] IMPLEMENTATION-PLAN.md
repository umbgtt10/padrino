# padrino — implementation plan

> **Retired 2026-12-06, at the owner's word, every slice built.** What still binds went where it is read: the
> additivity rules (§1) and each slice's routine (§5) are
> [`P1-ADR-EverySliceOnlyAdds`](../ADRs/P1-ADR-EverySliceOnlyAdds.md); what waits until a protocol asks (§4) is the
> README's roadmap and the specification's "Not yet". What follows is the plan as it last stood, the record of the order
> padrino was built in.

**Status: written 2026-11-29; all four slices built and released that day, 0.2.0 to 0.5.0, and a fifth, 0.6.0, from
§4, when Raft asked.** The decisions are the ADRs in [`ADRs/`](../ADRs/README.md); the purpose, the vocabulary and the
commands are [`DESIGN.md`](../DESIGN.md). This document says in what order padrino is built, and the rules that keep each
step additive.

## 1. Additivity

The specification covers all four targets from the start, and the code grows as each needs it
([`DESIGN.md`](../DESIGN.md), the order). A later slice therefore never changes what an earlier one answers. Six rules hold
every slice to that ([`P1-ADR-TheEvidenceShapesAreLeftOpen`](../ADRs/P1-ADR-TheEvidenceShapesAreLeftOpen.md)):

1. **A slice only adds:**
   - commands, outputs, rejections and failures;
   - values of the evidence, the rule and the root;
   - origins, construction parameters, capabilities and checkpoint fields.

   It never changes one that exists.
2. **A slice adds rows to an existing command only for situations its own additions create.** `RuleNotMet` exists
   only once a rule can need more than one signer.
3. **A field added later is optional, and its absence reproduces the earlier behaviour:** no slot, no group key, no
   retention, no admissions bound, no warrant on a revocation.
4. **A statement only grows:** a field added later is written after the earlier ones, and only when given.
5. **Every released vector passes unchanged on every later version.** `spec/released.json` lists them by id, version
   and digest; one found defective is withdrawn openly, never edited.
6. **A command lands complete,** every situation it has, in one slice.

In the crate, the rows sit under `rows/` by what they ask -- the form, the books, the evidence and its signers, the
rule, the shares, a transcript -- so a slice adds a file or a method there, and a dispatch arm.

## 2. The slices

Each slice is a release: a specification version, a changelog entry, a tag. Tagging and publishing are the owner's:
on 2026-11-29 the owner asked for every slice to be released, on GitHub and crates.io, as it is built.

| slice | release | adds | for |
|---|---|---|---|
| **1. Credentials** | 0.2.0 | everything listed below | the crash-tolerant protocol |
| **2. Quorums** | 0.3.0 | the rules `AtLeast { signers }` and `Named { signer }` over individual signatures, their failures; epoch changes certified by a quorum; a claim's optional slot; the verified claims' book with a retention the deployment states, a certificate seen twice checked once; the equivocation query -- an accept-everything adapter, for measurements, being an implementer's | IBFT |
| **3. Aggregates** | 0.4.0 | evidence `Aggregate { scheme, signers, signature }` and `Threshold { signature }`; shares checked and combined; an epoch's optional group key; the aggregate and threshold capabilities | HotStuff |
| **4. Shares** | 0.5.0 | the common coin's shares; key-generation transcripts, the group key they yield held for the next epoch and taken by its certification; decryption shares checked; the key generation and decryption share capabilities | HoneyBadger BFT |
| **5. An admissions bound** | 0.6.0 | an optional bound on the admissions book, given at the origin beside the retention, the oldest admission forgotten past it, the bound shown in the checkpoint | the crash-tolerant protocol, admitting newcomers by credential |

All five are released, on GitHub and crates.io. Slice 5 was §4's, built when the crash-tolerant protocol asked.

**Slice 1, credentials, holds:**
- A fresh instance (the instance id), the capabilities -- single signatures and batches -- the observer, receipts.
- `TrustAuthority`: an authority's id and keys.
- `FoundEpoch` and `CertifyEpoch`: epochs from either root, consecutive, never changed.
- `PresentCredential`: admission -- a newcomer's credential checked, answered, recorded.
- `RevokeMember`: revocation, the protocol's word.
- `VerifyClaim`: a claim, individual signatures, the rule `AnyMember`.
- The queries `ShowEpoch` and `ShowBooks`, the checkpoint and every vector's final state.

**Slice 1 also lays the ground, as the siblings' first slices did:** the workspace by role
([`P2-ADR-WorkspaceLaidOutByRole`](../ADRs/P2-ADR-WorkspaceLaidOutByRole.md)); the gates, `just stage1` and
`just stage2` on serge4rust; the pinned toolchain; the commit-score hook; the specification's conventions, its
statements and its toy scheme; the model; every tier of the ladder; the vocabulary test.

It is the largest slice by far.

## 3. Integration

**The crash-tolerant protocol, after slice 1**, on the owner's word: admitting a server beyond an allow-list, a
server back under a new identity, a member's key revoked ([`DESIGN.md`](../DESIGN.md), what waits on it). Its
integration point -- a plug-in behind a port of its own, as cartel's was -- is built in its repository, not here.

**IBFT, after slice 2**: every message's signature, its certificates, its validator set's changes.

**HotStuff and HoneyBadger BFT**, after slices 3 and 4, once their protocols are in view.

## 4. Later, when a protocol asks

None is built ahead of need. Each arrives as a new command, origin, value or optional field, never a change:
- restoring an instance from a checkpoint, a new origin;
- a revocation warranted by the authority or the chain, an optional field on `RevokeMember`;
- ceasing to trust an authority, a command;
- a member id of the caller's own type, a defaulted type parameter with its encoding injected
  ([`P1-ADR-MembersAreNumbers`](../ADRs/P1-ADR-MembersAreNumbers.md));
- a standard certificate format for a transport.

## 5. Each slice's routine

1. **The specification first:** the prose, the matrix's rows, the schema, the vectors, and `released.json` at the
   release.
2. **The specification's model,** answering the new vectors.
3. **The crate, test first.** Each test is seen failing on its assertion before its code exists.
4. **Every tier the slice touches.**
5. **Stages 1 and 2 green,** 100% coverage under every tier and under the vectors alone.
6. **The release:** the version and the changelog; the tag and crates.io, the owner's.

Mutation testing is the house's sentinel, run on its own server against what is pushed; its survivors are answered
in a round of their own.
