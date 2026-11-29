# P0-ADR-NoStdZeroUnsafe

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P0 (axiom)

## Context

padrino runs inside its protocols on every deployment they have, from a microcontroller to processes in a cluster:
ideally the same source, the same crate. A credentials bookkeeper is also where a memory-safety bug costs most.

## Decision

`#![no_std]` with `alloc`, and `#![forbid(unsafe_code)]`, in the crate, in its model and in every adapter.

## Forcing constraints / Evidence

The target set makes `std` unavailable on one end. Checking signatures needs no `unsafe` of padrino's own; an
adapter's dependencies are judged on their own merits, by the dependency gate.

## Rejected alternatives

**`std`.** Rejected: it excludes bare metal.

**`#![deny(unsafe_code)]`.** Rejected: `deny` can be lifted locally; `forbid` cannot.

## Consequences

- State is `alloc` collections, BTree only: their order is deterministic.
- No threads, no `std`-only types.
- The Ed25519 adapter takes `ed25519-dalek` without its default features, so it builds without `std` too.

## Enforcement

- The crate-root attributes, enforced by the compiler.
- Stage 1 builds the crate, the model and the Ed25519 adapter for `thumbv7em-none-eabihf`.

## Related

faction's, beggar's and cartel's ADRs of the same name.
