# padrino: the design

Status: **design**. Nothing here is built yet. What is decided, what is proposed and what is still open are kept
apart, so a proposal is never read as a decision. Rewritten on 2026-11-29, when the owner settled what padrino is
for and where its edges are.

The siblings' READMEs name the fourth bookkeeper `notary`, its working title until 2026-11-27.

---

## What it is for

padrino serves any consensus protocol that must trust something it cannot see. Four are its targets, in this order:

| protocol | what it asks of padrino | when |
|---|---|---|
| Raft | who may join, on whose word; a member removed, revoked; a server that lost its storage, back under a new identity; the keys behind its transports' certificates | first, release 0.2.0 |
| IBFT | every message's signature; certificates of individual signatures, a quorum or one named signer; the validator set changed at a stated height, certified by the set before | next, release 0.3.0 |
| HotStuff | quorum certificates as one aggregate or one threshold signature; votes combined into a certificate; timeout certificates; reconfiguration | later, release 0.4.0 |
| HoneyBadger BFT | the common coin's shares; decryption shares; a fresh key generation on every change of the set | furthest, release 0.5.0 and on |

None is named in padrino. Each protocol translates for it at one integration point, as it does for the other three
bookkeepers.

---

## Decided

### The one question it answers

**Does this claim hold, given this evidence, checked against this epoch's signers, by this rule?**

- **A claim** is a kind and a digest: "this block at this height", "this server may join", "the coin of this round".
  The kind is a tag the protocol chooses and padrino never interprets, as faction never interprets a peer's id.
- **Evidence** is signatures, in one of four shapes, each tagged with its scheme:
  - individual signatures, one a signer;
  - an aggregate: one signature, and which signers it stands for;
  - a threshold signature: one signature under the group's key;
  - shares: partial signatures, to be combined.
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

### Cryptography, injected by capability

A deployment injects the capabilities it can afford, each a trait of its own: single signatures; batches; aggregates;
threshold verification, with shares checked and combined; key-generation transcripts; digests. padrino names no
scheme. Keys and signatures are opaque bytes tagged with a scheme identifier, and evidence in a scheme the deployment
did not inject is refused, never guessed at. It is the first of the four bookkeepers with a behavioural dependency:
the others are generic over values they never interpret.

### The order

- **padrino is built next,** at the owner's word of 2026-11-29. This supersedes the earlier "after the protocol it
  first serves has its seven-board hardware cluster".
- **The specification covers all four targets from the start,** so the model is never reshaped; **the code grows as
  each target needs it:**
  - **0.2.0, for Raft:** epochs from either root, admission, revocation, single signatures and their batches, the
    books of epochs, admissions and revocations, the observer, the conformance vectors, and a known-answer adapter
    for Ed25519 (RFC 8032);
  - **0.3.0, for IBFT:** the rules over individual signatures, a quorum and a named signer; epoch changes certified
    by a quorum; the verified claims' books and the equivocation query; and an adapter that accepts everything, for
    measurements that take verification out of the loop;
  - **0.4.0, for HotStuff:** aggregates and threshold signatures, shares checked and combined, a group's key for
    each epoch;
  - **0.5.0 and on, for HoneyBadger BFT:** the common coin's shares, key-generation transcripts, decryption shares.

### What a microcontroller can afford is measured, not assumed

Aggregate and threshold signatures rest on pairings, far slower than Ed25519 on a microcontroller. Which capabilities
a board injects is decided on its measured costs; a protocol that needs pairings on a board may need another scheme,
or the accelerator adapter.

### Testing

Conformance vectors use a toy scheme, so the model is tested apart from any real cryptography; each real adapter is
tested against published known-answer vectors, such as RFC 8032's for Ed25519.

---

## Proposed, to confirm when the specification is written

- **Laid out as the siblings are:** a specification first, with its model, vectors and conformance suite; a
  numbered receipt for every call, and an observer told each call and its answer; generic over the peer id, as
  faction is since its phase 6.
- **A slot is the claim's,** stated by the protocol beside its kind -- a height and a round, a view -- so that the
  equivocation query compares only claims of one slot.
- **The verified claims' retention is stated by the deployment,** as beggar's is, with no default.

---

## Open

- Where the keys live on a microcontroller.
- Which capabilities each board can afford, once measured.
- How a transport presents its certificate to padrino: a standard certificate format, or the raw key and its proof.
- Whether checking a decryption share needs a proof capability of its own, or is one of the threshold capabilities.

---

## What waits on it

- Admitting a server beyond an allow-list.
- A server that lost its storage, rejoining as a new member.
- Revoking and rotating a member's transport certificate.
- Validators admitted, removed and changed with their keys certified, rather than derived.
- Later: nodes running in browsers, each admitted on its own credentials.
