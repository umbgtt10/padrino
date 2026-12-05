# Open Points

What is open, with what it would cost and what it would change. An item leaves for `docs/ADRs/` or the implementation
plan once decided.

---

## A claim is copied for books that keep none (2026-12-05)

`Clerk::verify` builds the record of a claim it held -- `VerifiedClaim`, the claim and its signers each cloned -- and
hands it to `Books::keep`, which only then looks at the retention and, with none, drops it. Books founded with
`retention: None` pay for a record they never keep, on every claim they hold.

**Where it was measured.** IBFT checks every signature it verifies as a claim (`etheram-ibft`, branch `restructure`,
2026-12-04): one `VerifyClaim` per signature, `Rule::Named`, one individual signature, retention none, as a node
that keeps no claim needs. Its signed profile -- seven nodes, twenty blocks, every signature checked -- went up 51.6%
in allocations against the Ed25519 checks it replaced, by `cargo stingy4rust`. Beside the repository, one such check,
the command built outside, a counting allocator:

| | allocations inside `process` |
|---|---|
| Padrino 0.6.0 | 13 |
| the record built only when the books retain | 11 |

The second row was a throwaway prototype: `Books::retains`, the retention asked before the record is built, nothing
else changed.

**What would answer it.** Build the record only when the books keep one. It changes no output and no decision: books
with no retention keep nothing either way, and the claim is still verified and recorded in the one step
[P1-ADR-VerifyAndRecordAreOneStep](ADRs/P1-ADR-VerifyAndRecordAreOneStep.md) asks for. The other eleven are the
statement written, the evidence's rows and the signers answered, which a held claim's output needs.

The owner's to decide.
