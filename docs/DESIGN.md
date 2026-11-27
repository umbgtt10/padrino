# padrino: the design so far

Status: **design**. Nothing here is built yet. What is decided, what is proposed and what is still open are kept
apart, so a proposal is never read as a decision.

The siblings' READMEs name the fourth bookkeeper `notary`, its working title until 2026-11-27.

---

## Decided

- **Cryptography is injected.** A trait brings the schemes in; `padrino` names none. It is the first of the four
  bookkeepers with a behavioural dependency: the others are generic over values they never interpret.
- **Both trust roots.** An operator's certificate authority, and a self-certifying chain in which each member
  vouches for the next. The port therefore carries a digest as well as verification.
- **Its place in the order.** Built after the protocol it first serves has its seven-board hardware cluster.

---

## Proposed, to confirm when the design starts

- **The port verifies and never signs.** Signing belongs to the node or a board's secure element, so key custody
  stays outside `padrino`.
- **Claims and evidence.** Each item is a claim with its evidence, checked against a set of signers, so BLS
  aggregates and threshold-signed quorum certificates fit.
- **Opaque material.** Keys and signatures are opaque bytes tagged with a scheme identifier.
- **Batches, one answer.** Verification takes a batch, and accepts or rejects identically however the adapter
  checks it, on a CPU or offloaded to an accelerator.
- **Synchronous, `no_std`, atomic.** Verifying and recording a result is one step that is never interrupted.
- **Testing.** Conformance vectors use a toy scheme; real adapters are tested against published known-answer
  vectors, such as RFC 8032's for Ed25519.

---

## Open

- Where the keys live on a microcontroller.
- Whether one deployment may combine both roots: a certificate authority for identity, a chain for admission.

---

## What waits on it

- Admitting a server beyond an allow-list.
- A server that lost its storage, rejoining as a new member.
- Later: nodes running in browsers, each admitted on its own credentials.
