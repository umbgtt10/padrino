# P1-ADR-ConformanceOnAToyScheme

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

padrino's answers depend on whether signatures verify. Vectors signed with a real scheme would tie every
implementation to that scheme, and no reader could check a signature by eye. Yet a real adapter must be shown to
answer as its scheme's standard says.

## Decision

**The model is tested apart from any real cryptography.** The specification defines a toy scheme: a key is any
bytes, and the signature of a statement under a key is the key's bytes followed by the statement's bytes. A signature
verifies exactly when it is that. Every vector's instance is created with the toy scheme injected under schemes 1 and
2, and no other; an implementation conforms when it answers every vector alike with the toy scheme as single
signatures alone, and as single signatures and batches.

**Each real adapter is tested against published known-answer vectors.** `padrino-ed25519`, in `crates/ed25519/`,
verifies Ed25519 for a scheme number the deployment gives, and is tested against RFC 8032 §7.1's vectors: each
verifies; each altered -- a bit of the signature, of the message, another key -- does not; and its batches answer as
its singles.

## Forcing constraints / Evidence

**Trivially checkable.** A toy signature carries its statement whole, so a reader sees what was signed, and a
statement written wrong shows as a signature refused.

**Hopeless as cryptography,** deliberately: anyone can forge it. It is injected only where conformance is the point.

## Rejected alternatives

**An accept-everything adapter for the vectors.** Rejected: `SignatureInvalid` could never arise. It arrives in 0.3.0
for measurements that take verification out of the loop, as the design says.

**The toy scheme inside the crate.** Rejected: a forgeable scheme one import away from production. It lives in
`validation/`, with the model's own reading of it in `crates/spec-model/`.

## Consequences

The ladder, the cluster simulation and the memory tier share the toy scheme from one package, `padrino-toy-scheme`,
in `validation/`.

## Enforcement

The conformance tier's two runs; the Ed25519 adapter's known-answer tests; the coverage gate over each.

## Related

[P0-ADR-CryptographyIsInjectedByCapability](P0-ADR-CryptographyIsInjectedByCapability.md),
[P1-ADR-BatchesAnswerAsSingles](P1-ADR-BatchesAnswerAsSingles.md).
