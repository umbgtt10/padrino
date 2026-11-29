# P1-ADR-ConformanceOnAToyScheme

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P1 (derived)
- **Amended:** 2026-11-29 -- padrino ships no adapter: the cryptography a deployment injects is its implementer's choice
  (the owner's word).

## Context

padrino's answers depend on whether signatures verify. Vectors signed with a real scheme would tie every
implementation to that scheme, and no reader could check a signature by eye. A real adapter must still answer as
its scheme's standard says, and that is its implementer's to show.

## Decision

**The model is tested apart from any real cryptography.** The specification defines a toy scheme: a key is any bytes,
and the signature of a statement under a key is the key's bytes followed by the statement's bytes. A signature verifies
exactly when it is that. From 0.4.0 it also aggregates, signs under a group key and combines shares, and from 0.5.0
reads transcripts and checks decryption shares (SPEC §17). Every vector's instance is created with the toy scheme
injected under schemes 1 and 2, and no other; an implementation conforms when it answers every vector alike with the toy
scheme for every shape without batches, and with batches as well.

**A real adapter is its implementer's, and so are its tests.** padrino ships none: which cryptography a deployment
injects is its implementer's choice (amended 2026-11-29). An implementer tests theirs against its scheme's published
known-answer vectors -- for Ed25519, RFC 8032 §7.1's: each verifies; each altered -- a bit of the signature, of the
message, another key -- does not; and its batches, if it offers them, answer as its singles.

## Forcing constraints / Evidence

**Trivially checkable.** A toy signature carries its statement whole, so a reader sees what was signed, and a
statement written wrong shows as a signature refused.

**Hopeless as cryptography,** deliberately: anyone can forge it. It is injected only where conformance is the point.

## Rejected alternatives

**An accept-everything adapter for the vectors.** Rejected: `SignatureInvalid` could never arise. An adapter that
accepts everything, for measurements that take verification out of the loop, is an implementer's to write: padrino ships
no adapter (amended 2026-11-29).

**The toy scheme inside the crate.** Rejected: a forgeable scheme one import away from production. It lives in
`validation/`, with the model's own reading of it in `crates/spec-model/`.

## Consequences

The ladder, the cluster simulation and the memory tier share the toy scheme from one package, `padrino-toy-scheme`,
in `validation/`.

## Enforcement

The conformance tier's two runs; the coverage gate over them.

## Related

[P0-ADR-CryptographyIsInjectedByCapability](P0-ADR-CryptographyIsInjectedByCapability.md),
[P1-ADR-BatchesAnswerAsSingles](P1-ADR-BatchesAnswerAsSingles.md).
