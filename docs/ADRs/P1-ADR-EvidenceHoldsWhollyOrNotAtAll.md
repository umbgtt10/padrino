# P1-ADR-EvidenceHoldsWhollyOrNotAtAll

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

Evidence may carry several signatures. Some may be an outsider's, a revoked member's, in a scheme the deployment
cannot check, or forged. A verifier that counts the good ones and ignores the rest answers "holds" for evidence that
carried a forgery.

## Decision

Evidence holds only if every signature in it is genuine; otherwise it fails, and the failure names the first fault
in a fixed order, the lowest signer or scheme at fault:
1. `UnknownSigner`: a signer not in the set the warrant names;
2. `SignerRevoked`: a signer revoked, where the set is an epoch's;
3. `SchemeNotInjected`: a signature in a scheme no capability verifies;
4. `KeyNotHeld`: a signer holding no key in its signature's scheme;
5. `SignatureInvalid`: a signature that does not verify over the statement.

Evidence with no signature, or naming a signer twice, is not evidence at all: the command is refused for its form.
Once every signature is genuine, the rule decides; under `AnyMember`, the only rule of 0.2.0, it then holds, and the
answer names every signer, in ascending order.

## Forcing constraints / Evidence

**Strict is safe.** A claim passed by padrino is backed by nothing but genuine signatures; a protocol that wants to
tolerate an outsider's signature drops it before asking.

**Cheapest first.** Membership and revocation are read from the books; a signature is checked last, and only once
everything else about the evidence is sound.

**The lowest, so the answer is one.** Two implementations meeting the same evidence name the same fault.

## Rejected alternatives

**Outsiders ignored, as IBFT's commit certificates ignore them today.** Rejected as the default: it is one protocol's
rule. If a protocol asks, it arrives as a rule of its own, never a change to this one.

**Every fault reported.** Rejected: one answer per command; the log holds the evidence beside it.

## Consequences

`RuleNotMet` -- too few signers -- cannot arise under `AnyMember` with non-empty evidence. It arrives with 0.3.0's
`AtLeast` and `Named` rules, a row their own addition creates.

## Enforcement

The failure rows of the matrix, in this order; the exhaustive matrix tier over small sets and evidence.

## Related

[P1-ADR-OneEntryPointOneOutput](P1-ADR-OneEntryPointOneOutput.md); cartel's `P1-ADR-AClaimIsExaminedAsFacts`, the
counting side of the same certificates.
