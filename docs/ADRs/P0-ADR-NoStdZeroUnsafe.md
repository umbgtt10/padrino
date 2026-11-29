# P0-ADR-NoStdZeroUnsafe

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P0 (axiom)
- **Amended:** 2026-11-29 -- padrino ships no adapter: the cryptography a deployment injects is its implementer's choice
  (the owner's word).

## Context

padrino runs inside its protocols on every deployment they have, from a microcontroller to processes in a cluster:
ideally the same source, the same crate. A credentials bookkeeper is also where a memory-safety bug costs most.

## Decision

`#![no_std]` with `alloc`, and `#![forbid(unsafe_code)]`, in the crate and in its model.

## Forcing constraints / Evidence

The target set makes `std` unavailable on one end. Checking signatures needs no `unsafe` of padrino's own; an
implementer's adapter, and what it depends on, are the implementer's to judge.

## Rejected alternatives

**`std`.** Rejected: it excludes bare metal.

**`#![deny(unsafe_code)]`.** Rejected: `deny` can be lifted locally; `forbid` cannot.

## Consequences

- State is `alloc` collections, BTree only: their order is deterministic.
- No threads, no `std`-only types.

## Enforcement

- The crate-root attributes, enforced by the compiler.
- Stage 1 builds the crate and the model for `thumbv7em-none-eabihf`.

## Related

faction's, beggar's and cartel's ADRs of the same name.
