# P1-ADR-OneEntryPointOneOutput

- **Status:** Accepted
- **Date:** 2026-11-29
- **Priority:** P1 (derived)

## Context

A bookkeeper reached through several entrances, or one that throws on bad input, cannot be enumerated, replayed or
written down as one function. A verifier that returns `bool` loses why.

## Decision

padrino has one entry point, `process(command)`, which takes `&mut self` and returns exactly one output for every
command -- a query, a refused command and evidence that failed included -- on a numbered receipt, and never panics.

Three kinds of output:
- **what happened:** `AuthorityTrusted`, `EpochFounded`, `EpochCertified`, `TranscriptRecorded { group_key }`,
  `NewcomerAdmitted`, `MemberRevoked`, `ClaimHeld { signers }`, `SharesCombined { signature }`,
  `DecryptionSharesChecked { signers }`, and the queries' answers;
- **`EvidenceFailed(failure)`:** the command was well formed and askable, and its evidence does not make it hold --
  the failure says why;
- **`CommandRejected(rejection)`:** the command could not be asked: its form is wrong, or it contradicts the books.

## Forcing constraints / Evidence

**Totality** is what the matrix and the log rest on: every command in every situation has a row, and every call
leaves a line.

**A failed claim is an answer, not a refusal.** "Does this claim hold?" "No: the signature of member 3 does not
verify" is the question answered. A command naming an epoch padrino does not hold has not been asked at all. The two
are told apart in the log, and a credential's failed evidence is recorded where a refused command never is
([P1-ADR-AnAdmissionIsRecordedNotGranted](P1-ADR-AnAdmissionIsRecordedNotGranted.md)).

## Rejected alternatives

**`Result`, or `bool`.** Rejected: a refusal drops out of the record, and `false` says nothing of why.

**Failures as rejections.** Rejected: the admissions book would have to record a refused command, and the log could
not tell a malformed call from a forged signature.

## Consequences

**Outputs carry what happened, never what was asked:** the command is beside the output in the log. `ClaimHeld`
names its signers, in ascending order, because they are what the protocol builds on.

**The matrix is checked in a fixed order:**
1. the command's form;
2. the books: the epochs, the transcripts, the authorities, the revocations;
3. the evidence, signature by signature;
4. the effect.

The first row that applies is the output.

**Queries are commands:** `ShowEpoch`, `ShowEquivocations` and `ShowBooks`, numbered and logged like the rest.

## Enforcement

The decision table; the conformance vectors; the exhaustive matrix tier against the model.

## Related

cartel's and beggar's ADRs of the same name; faction's `P1-ADR-SingleEntryPoint`.
