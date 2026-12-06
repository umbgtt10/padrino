# P1-ADR-EverySliceOnlyAdds

- **Status:** Accepted -- written 2026-11-29 as the implementation plan's §1 and §5, recorded here on 2026-12-06,
  when the owner retired the plan, every slice built
- **Date:** 2026-12-06
- **Priority:** P1 (derived)

## Context

padrino was built in slices, each a release -- 0.2.0 to 0.6.0, credentials, quorums, aggregates, shares and an
admissions bound -- in the order its implementation plan set. The plan is retired, every slice it planned built:
[`../history/[IMPLEMENTED] IMPLEMENTATION-PLAN.md`](../history/%5BIMPLEMENTED%5D%20IMPLEMENTATION-PLAN.md) is the record
of that order. Two of its parts still bind every release: the rules that keep a release additive, and the routine a
slice follows.

## Decision

The specification covers all four targets from the start, and the code grows as each needs it
([`../DESIGN.md`](../DESIGN.md), the order). A later slice therefore never changes what an earlier one answers. Six rules
hold every slice to that:

1. **A slice only adds:**
   - commands, outputs, rejections and failures;
   - values of the evidence, the rule and the root;
   - origins, construction parameters, capabilities and checkpoint fields.

   It never changes one that exists.
2. **A slice adds rows to an existing command only for situations its own additions create.** `RuleNotMet` exists
   only once a rule can need more than one signer.
3. **A field added later is optional, and its absence reproduces the earlier behaviour:** no slot, no group key, no
   retention, no admissions bound, no warrant on a revocation.
4. **A statement only grows:** a field added later is written after the earlier ones, and only when given.
5. **Every released vector passes unchanged on every later version.** `spec/released.json` lists them by id, version
   and digest; one found defective is withdrawn openly, never edited.
6. **A command lands complete,** every situation it has, in one slice.

In the crate, the rows sit under `rows/` by what they ask -- the form, the books, the evidence and its signers, the
rule, the shares, a transcript -- so a slice adds a file or a method there, and a dispatch arm.

## Forcing constraints / Evidence

**A log outlives the release that wrote it.** If a later release changed what an earlier one answers, every log and
every vector of the earlier one would be lost ([P1-ADR-TheEvidenceShapesAreLeftOpen](P1-ADR-TheEvidenceShapesAreLeftOpen.md)).

**A command added in parts changes its answers.** A situation added later to a command would change what it answered
before, so a command lands with every situation it has.

## Enforcement

Each slice's routine:

1. **The specification first:** the prose, the matrix's rows, the schema, the vectors, and `released.json` at the
   release.
2. **The specification's model,** answering the new vectors.
3. **The crate, test first.** Each test is seen failing on its assertion before its code exists.
4. **Every tier the slice touches.**
5. **Stages 1 and 2 green,** 100% coverage under every tier and under the vectors alone.
6. **The release:** the version and the changelog; the tag and crates.io, the owner's.

The conformance tier fails on a released vector missing or changed. Mutation testing is the house's sentinel, run on
its own server against what is pushed; its survivors are answered in a round of their own.

## Related

[P1-ADR-TheEvidenceShapesAreLeftOpen](P1-ADR-TheEvidenceShapesAreLeftOpen.md) -- the shapes left open so a slice can
add; [P0-ADR-SpecificationIsNormativeCrateIsReference](P0-ADR-SpecificationIsNormativeCrateIsReference.md) -- why the
specification comes first; [P2-ADR-TestingLadder](P2-ADR-TestingLadder.md) -- the tiers a slice touches.
