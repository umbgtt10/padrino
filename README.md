# padrino

**A `no_std`, protocol-independent credentials bookkeeper. Nobody gets in without someone vouching for them.**

Every distributed protocol is asked to trust something it cannot see: a server asking to join, a validator's
certificate, the votes carried inside a quorum certificate. Each protocol checks those inline, welded to one
cryptographic scheme, tested only through the protocol, and written again by the next one.

`padrino` will take the checking out: a bookkeeper that keeps the books on who may join and on whose word, and
checks every claim against the evidence it carries — deciding nothing else.

**Status: design.** Version 0.1.0 holds the name and carries no API. The first release with one is 0.2.0, as with
its siblings. The design so far is in [`docs/DESIGN.md`](docs/DESIGN.md).

---

## What padrino will do

- **Admission:** who may join a cluster, and on whose word.
- **Evidence:** whether a claim carries what makes it true.
- **Signers:** which signers stand behind a certificate, so aggregated and threshold signatures fit.

It **verifies and never signs**. Keys stay where they belong: with the node, or in a board's secure element.

Its targets, in order: a crash-tolerant protocol first, then IBFT, HotStuff, and HoneyBadger BFT -- and any
protocol that must trust what it cannot see. One question serves them all: does this claim hold, given this
evidence, checked against this epoch's signers, by this rule?

---

## The name

In Italian, a *padrino* is both the godfather of the family and the sponsor who vouches for you at a baptism.
`padrino` supports both ways a member gets in: an operator's certificate authority, and a chain in which each
member vouches for the next.

---

## Design principles

The same as its siblings':

- `no_std`, zero `unsafe`.
- Protocol-independent: it knows no consensus protocol, and the protocol translates for it at one integration
  point.
- Technology-independent: cryptography comes in through an injected trait, so no scheme is wired in.
- Specified before it is built, with conformance vectors.

---

## Siblings

`padrino` is one of four bookkeepers a consensus protocol orchestrates, none aware of the others:

| Bookkeeper | Keeps |
|---|---|
| [`faction`](https://crates.io/crates/faction) | Membership: whether the cluster is ready, who joins and leaves, who still answers |
| [`beggar`](https://crates.io/crates/beggar) | Recovery: which chunks of a transfer have moved, at both ends |
| `padrino` | Credentials: who may join and on whose word, every claim checked against its evidence — in design |
| [`cartel`](https://crates.io/crates/cartel) | Consensus: who voted for what, and when a threshold is reached |

---

## License

MIT. See [LICENSE](./LICENSE).
