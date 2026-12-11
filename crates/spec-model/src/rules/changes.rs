// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::string::String;
use alloc::vec::Vec;
use serde_json::Value;

use crate::call::Call;
use crate::records::admission::Admission;
use crate::records::backing::Backing;
use crate::records::certification::Certification;
use crate::records::credential_answer::CredentialAnswer;
use crate::records::epoch_record::EpochRecord;
use crate::records::instance_state::InstanceState;
use crate::records::verified_claim::VerifiedClaim;
use crate::rules::group_keys::GroupKeys;
use crate::value_reader::ValueReader;

// The change a row makes to the books (§8 to §12), applied to the books given:
// an authority trusted; an epoch held, founded or certified with its warrant's
// backing and its group key, taking a transcript's and forgetting those below
// it, the oldest epoch forgotten past the epochs bound -- never the latest,
// which a bound of 0 holds alone (§5, §10); a transcript's group key held for
// its epoch; a credential recorded after those before it,
// admitted, or refused with the failure its evidence met, under the instance's
// admissions bound (§11); a member revoked; a claim held, kept under the
// instance's retention (§13). Every other row changes nothing -- a rejection,
// a query, any other command's failure. The books keep what the command gave,
// in its order: the view writes the canonical order (§1).
pub struct Changes;

impl Changes {
    #[must_use]
    pub fn applied(row: &str, output: &Value, call: &Call, state: &InstanceState) -> InstanceState {
        let mut after = state.clone();
        let failure = output
            .get("EvidenceFailed")
            .filter(|_| call.name() == "PresentCredential");
        match (row, failure) {
            ("authority-trusted", _) => after.authorities.extend(call.holders()),
            ("epoch-founded", _) => {
                after
                    .epochs
                    .push(Self::record(call, state, Certification::Founded));
            }
            ("epoch-certified", _) => {
                let record =
                    Self::record(call, state, Certification::Certified(Self::backing(call)));
                after.transcripts.retain(|(epoch, _)| *epoch > record.epoch);
                after.epochs.push(record);
                after.epochs = Self::latest(
                    after.epochs,
                    state.epochs_bound.map_or(u64::MAX, |bound| bound.max(1)),
                );
            }
            ("transcript-recorded", _) => after.transcripts.push((
                call.number("epoch"),
                ValueReader::group_key(&output["TranscriptRecorded"]["group_key"]),
            )),
            ("newcomer-admitted", _) => {
                after.admissions = Self::recorded(call, state, CredentialAnswer::Admitted);
            }
            (_, Some(failure)) => {
                after.admissions =
                    Self::recorded(call, state, CredentialAnswer::Refused(failure.clone()));
            }
            ("member-revoked", _) => after.revoked.push(call.number("member")),
            ("claim-held", _) => after.verified = Self::kept(call, state),
            _ => {}
        }
        after
    }

    fn admission(call: &Call, answer: CredentialAnswer) -> Admission {
        Admission {
            newcomer: call.number("newcomer"),
            epoch: call.number("epoch"),
            keys: call.holders().remove(0).keys,
            backing: Self::backing(call),
            answer,
        }
    }

    // The warrant's root and rule, and the signers its evidence names.
    fn backing(call: &Call) -> Backing {
        Backing {
            root: String::from(call.root().expect("a warranted command names its root")),
            rule: call.rule().clone(),
            signers: call.named_signers(),
        }
    }

    // The claims kept once a claim is held (§5): it added after the others,
    // when there is a retention and none alike is kept, the oldest forgotten
    // past the retention.
    fn kept(call: &Call, state: &InstanceState) -> Vec<VerifiedClaim> {
        let mut kept = state.verified.clone();
        let Some(retention) = state.retention else {
            return kept;
        };
        let (kind, digest, slot) = call.claim();
        let mut signers = call.named_signers();
        signers.sort_unstable();
        let claim = VerifiedClaim {
            epoch: call.number("epoch"),
            kind,
            digest,
            slot,
            signers,
        };
        if !kept.contains(&claim) {
            kept.push(claim);
        }
        Self::latest(kept, retention)
    }

    // The last of a book's entries, as many as the most it keeps (§5): the
    // oldest forgotten.
    fn latest<T>(mut book: Vec<T>, most: u64) -> Vec<T> {
        let excess = book
            .len()
            .saturating_sub(usize::try_from(most).unwrap_or(usize::MAX));
        book.split_off(excess)
    }

    fn record(call: &Call, state: &InstanceState, certification: Certification) -> EpochRecord {
        EpochRecord {
            epoch: call.number("epoch"),
            members: call.holders(),
            group_key: GroupKeys::effective(call, state),
            certification,
        }
    }

    // The admissions once a credential is recorded (§5, §11): it added after
    // those before it, the oldest forgotten past the instance's admissions
    // bound, when it has one.
    fn recorded(call: &Call, state: &InstanceState, answer: CredentialAnswer) -> Vec<Admission> {
        let mut admissions = state.admissions.clone();
        admissions.push(Self::admission(call, answer));
        match state.admissions_bound {
            Some(bound) => Self::latest(admissions, bound),
            None => admissions,
        }
    }
}
