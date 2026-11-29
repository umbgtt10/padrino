# P1-ADR-MembersAreNumbers

- **Status:** Accepted -- settled for 0.2.0, for the owner's review
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

[`../DESIGN.md`](../DESIGN.md) proposed padrino generic over the peer id, as faction is since its phase 6, where a
peer id is any type implementing a marker trait, `Copy + Eq + Debug + Send` with no items. faction never reads a peer
id's value. padrino must: a statement binds every member's id, so padrino writes each as bytes
([P1-ADR-SignaturesCoverPadrinosStatements](P1-ADR-SignaturesCoverPadrinosStatements.md)).

## Decision

In 0.2.0 a member's id is a u64, as cartel's members are, written in a statement as eight bytes, big-endian. So are
an authority's id, a scheme, a claim's kind and an epoch.

## Forcing constraints / Evidence

**A marker trait cannot write bytes.** A trait with a method that does -- `fn bytes(&self)` -- is no longer a value
marker: stern4rust's `injected-dependencies` judges a parameter it bounds as a dependency, and every constructor
computing a member field would offend, as faction's did before the rule's 2026-11-18 amendment.

**Two nodes must write one id alike,** or their signatures never verify each other's statements. A caller's own
encoding would be a deployment-wide setting, an injected capability of its own.

**The protocols in view number their members.** A caller knowing its peers by something else maps them to small
handles, as faction's ADR advises for heap ids.

## Rejected alternatives

**Generic now, with an encoding capability injected beside the signatures.** Rejected for 0.2.0: a second seam and a
type parameter on every public type, for no consumer that asks.

**Ids as opaque bytes.** Rejected: every id an allocation on a microcontroller.

## Consequences

Should a protocol ask, the id becomes a defaulted type parameter, `u64` its default, with its statement encoding an
injected capability: a caller writing `Padrino` means what it meant, and the specification, whose vectors write ids as
u64, does not change.

## Enforcement

The schema's `u64` for every id.

## Related

faction's `P1-ADR-APeerIdOfTheCallersOwnType`.
