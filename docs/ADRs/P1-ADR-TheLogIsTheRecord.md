# P1-ADR-TheLogIsTheRecord

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

Who was admitted, on whose word, and why a credential was refused has to be reconstructible after the fact, from a
log padrino assumes nothing about: a line may be lost.

## Decision

Every call is answered with a receipt, logged as `(number, command, output)`. The receipt holds the output and a
number the instance counts itself, one more than the last, the first being 1.

- The books are rebuilt by replaying the receipts, given the same capabilities.
- A gap in the numbers proves a lost line.
- The checkpoint is a query, `ShowBooks`.

## Forcing constraints / Evidence

**The books are derivable.** `process` is total and deterministic, the capabilities deterministic in what they answer
([P1-ADR-BatchesAnswerAsSingles](P1-ADR-BatchesAnswerAsSingles.md)), so the books after a call follow from the books
before it and the command.

**padrino can count its calls itself.** A number is a count, not a time.

## Rejected alternatives

**An ordinal the caller supplies.** Rejected: a gap would prove loss only where the caller numbered every call.

**The full books on every call.** Rejected: they are derivable.

## Consequences

**The instance id**, a node and an incarnation, tells two instances' receipts apart.

**The checkpoint** holds the instance id, the authorities, every epoch's record, every admission held, the members
revoked, the admissions bound when the instance is given one, the verified claims with their retention when it has
one, the transcripts' group keys when any is held, and the next receipt's number.

**An instance has one origin: fresh.** A restarted node is a new instance under a new incarnation, and
learns its epochs again from what its protocol keeps: the founding, and each certification, whose evidence is
checked again. Restoring from a checkpoint is a later origin, when a protocol asks
([`../IMPLEMENTATION-PLAN.md`](../IMPLEMENTATION-PLAN.md) §4).

**Forgetting is safe.** A fresh instance trusts less, never more: an epoch it has not been shown is refused as not
held, so a crash can make padrino refuse a genuine claim, never accept a forged one.

## Enforcement

- The conformance vectors give every receipt.
- The property tier: every call's number is one more than the last.
- The replay tier: a log rebuilds every receipt; a dropped line is found.

## Related

beggar's and cartel's ADRs of the same name; faction's `P0-ADR-DeterministicReplayable`.
