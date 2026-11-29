# P1-ADR-VerifyAndRecordAreOneStep

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

Between verifying evidence and recording what it proves, a bookkeeper that yields -- to an executor, an interrupt, a
second caller -- can be read half-made, or record what another call has since changed: an epoch certified twice, a
credential admitted by a member revoked in between.

## Decision

Verifying and recording are one step: one `process` call, synchronous, never interrupted, `no_std`. A record is made
only as verified -- an epoch certified, a credential's answer -- and nothing reads a record half-made.

## Forcing constraints / Evidence

**The capabilities are synchronous.** Each answers in the call; none is `async`, none calls back.

**`&mut self` makes the step exclusive.** No second call can run inside the first.

**An atomic check is made cheaper, never interruptible.** A long batch is the adapter's to speed up -- a CPU, an
accelerator -- and padrino's to wait for.

## Rejected alternatives

**An `async` capability.** Rejected: the step could be interleaved, and `no_std` executors differ.

**Verify in one call, record in the next.** Rejected: the record would rest on a verification the books no longer
match.

## Consequences

A protocol that offloads verification to an accelerator does so inside the adapter, behind the synchronous trait.

## Enforcement

`process` takes `&mut self`; the capability traits' methods are synchronous and take `&self`.

## Related

[P0-ADR-CryptographyIsInjectedByCapability](P0-ADR-CryptographyIsInjectedByCapability.md).
