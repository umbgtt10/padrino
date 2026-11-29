# padrino — the inventory

What the protocols in view ask of credentials, and whose each book becomes: **padrino's**, **the protocol's**, or
**split**. It decides what leaves each protocol when it adopts padrino.

Written on 2026-11-29 from two sources, both inside this family's own documents:
- [`DESIGN.md`](DESIGN.md): what each target asks of padrino, and what waits on it, as the owner settled them;
- cartel's inventory (`docs/INVENTORY.md` in cartel, read on 2026-11-16 from `etheram-raft` `86ca6ae` and
  `etheram-ibft` `42faf4e6`), whose rows on evidence it marked the protocol's: they are the ones padrino takes.

The protocols' own repositories were not read for it: they are outside this repository's boundary. A reading row by
row, with paths, as cartel's, is the first step of each integration, on the owner's word.

## What decides the line

padrino keeps the books on credentials:
- which authorities are trusted;
- each epoch's signer set and how it was established;
- each credential presented and its answer;
- each member revoked;
- whether a claim holds, given its evidence, against an epoch's signers, by a rule.

padrino never:
- signs, or holds a secret key;
- decides who joins, or what befalls a faulty signer;
- counts votes -- that is cartel's;
- hashes what the protocol vouches for: the digest is the protocol's.

## The crash-tolerant protocol

| # | book | today | goes to |
|---|---|---|---|
| R1 | Who may join: an allow-list of servers, fixed in configuration. | protocol | **padrino**: a credential presented under the authority or a sponsor, answered and recorded, the book bounded from 0.6.0 |
| R2 | On whose word a server joined. | not kept | **padrino**: the admission's root, rule and signers |
| R3 | The voters of each configuration. | protocol | **split**: the configuration and its change are the protocol's; the signer set that results is **padrino's** next epoch |
| R4 | A member removed. | protocol, through its log | **split**: the removal is the protocol's; the revocation that follows is **padrino's** |
| R5 | A server that lost its storage, back under a new identity. | not possible beyond the allow-list | **padrino**: the old id revoked, the new one admitted |
| R6 | The keys behind its transports' certificates. | the transport's | **padrino**: each member's keys in its epoch; a handshake's signature checked as a claim |
| R7 | Membership: readiness, who answers, who joins and leaves. | faction | **faction**: unchanged |
| R8 | Votes and their thresholds. | cartel | **cartel**: unchanged |

## IBFT

From cartel's inventory, the rows it left the protocol's because they are evidence:

| # | book | cartel's row | goes to |
|---|---|---|---|
| I1 | Prepare and commit signatures per height, round and voter. | I8 | **padrino**: each verified as a claim; whether the verified claims are kept is 0.3.0's retention |
| I2 | Verifying a commit certificate: distinct signers, each in the set in force at its height, at least a quorum of valid signatures. | I10 | **split**: the signatures and their signers are **padrino's** (a claim, by `AtLeast`, 0.3.0); the count is cartel's (a claim examined) |
| I3 | Checking a NewView's view-change proofs: each a signature and a prepared certificate. | I5, I11 | **split**: the signatures **padrino's**; the senders' count cartel's; the locking rule the protocol's |
| I4 | The validator set in force at a height, scheduled changes included. | I18 | **padrino**: an epoch, certified by a quorum of the set before (0.3.0) |
| I5 | A proposer's two blocks at one height and round. | I14 | **padrino**: the equivocation query over verified claims (0.3.0); the consequence the protocol's |
| I6 | Replay protection: one sequence per peer and message kind. | I21 | **protocol**: message security, not credentials |

## HotStuff and HoneyBadger BFT

Not yet in view as code. What they ask is [`DESIGN.md`](DESIGN.md)'s first table: quorum certificates as one
aggregate or threshold signature, votes combined, timeout certificates, reconfiguration; the common coin's shares,
decryption shares, a fresh key generation on every change of the set. padrino has held what each asks since its
release, 0.4.0 for HotStuff and 0.5.0 for HoneyBadger BFT ([`IMPLEMENTATION-PLAN.md`](IMPLEMENTATION-PLAN.md) §2);
their rows are read when they are in view as code.

## Findings

1. **The crash-tolerant protocol has no credential books at all** (R1, R2, R5): an allow-list is its only gate. Slice
   1 gives it all three, and nothing it keeps today moves.
2. **IBFT's certificates are split three ways** (I2, I3): the signatures padrino's, the count cartel's, the locking
   rule IBFT's. The certificate's signers, once padrino names them, are what cartel examines.
3. **Epochs replace a validator set "at a height"** (I4): the height is IBFT's word; the epoch is padrino's, and the
   integration point maps one to the other.
4. **A member's removal and its revocation are two books** (R4): membership stays faction's and the protocol's;
   padrino stops trusting the signatures.
