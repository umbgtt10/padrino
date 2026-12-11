// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use serde_json::Value;
use serde_json::json;

use crate::encoding::Encoding;
use crate::records::admission::Admission;
use crate::records::backing::Backing;
use crate::records::certification::Certification;
use crate::records::credential_answer::CredentialAnswer;
use crate::records::epoch_record::EpochRecord;
use crate::records::group_key::GroupKey;
use crate::records::instance_state::InstanceState;
use crate::records::verified_claim::VerifiedClaim;

// What an instance shows of its books, in the specification's encoding and
// canonical order (§1): epochs ascending, admissions and the claims kept in the
// order presented and held, the rest as the encoding orders them; the
// admissions bound shown only when the instance is given one, its epochs'
// ascent only when they ascend and their bound only when it is given one, the
// claims kept only when it has a retention, the transcripts only when any is
// held.
pub struct View;

impl View {
    // The checkpoint (§15).
    #[must_use]
    pub fn checkpoint(state: &InstanceState) -> Value {
        let mut epochs: Vec<&EpochRecord> = state.epochs.iter().collect();
        epochs.sort_by_key(|record| record.epoch);
        let mut checkpoint = json!({
            "instance": {
                "node": Encoding::number(state.node),
                "incarnation": Encoding::number(state.incarnation),
            },
            "authorities": Encoding::holders(&state.authorities, "authority"),
            "epochs": epochs.into_iter().map(Self::epoch_record).collect::<Vec<Value>>(),
            "admissions": state.admissions.iter().map(Self::admission).collect::<Vec<Value>>(),
            "revoked": Encoding::numbers(&state.revoked),
            "next_receipt": Encoding::number(state.next_receipt),
        });
        if let Some(bound) = state.admissions_bound {
            checkpoint["admissions_bound"] = Encoding::number(bound);
        }
        if state.ascending_epochs {
            checkpoint["ascending_epochs"] = Value::Bool(true);
        }
        if let Some(bound) = state.epochs_bound {
            checkpoint["epochs_bound"] = Encoding::number(bound);
        }
        if !state.transcripts.is_empty() {
            let by_epoch: BTreeMap<u64, &GroupKey> = state
                .transcripts
                .iter()
                .map(|(epoch, key)| (*epoch, key))
                .collect();
            checkpoint["transcripts"] = by_epoch
                .into_iter()
                .map(|(epoch, key)| json!({"epoch": Encoding::number(epoch), "group_key": Encoding::group_key(key)}))
                .collect();
        }
        if let Some(retention) = state.retention {
            checkpoint["verified"] = json!({
                "retention": Encoding::number(retention),
                "claims": state.verified.iter().map(Self::verified_claim).collect::<Vec<Value>>(),
            });
        }
        checkpoint
    }

    // An epoch's record (§5), as `ShowEpoch` and the checkpoint show it.
    #[must_use]
    pub fn epoch_record(record: &EpochRecord) -> Value {
        let certification = match &record.certification {
            Certification::Founded => Encoding::variant("Founded", json!({})),
            Certification::Certified(backing) => {
                Encoding::variant("Certified", Self::backing(backing))
            }
        };
        let mut shown = json!({
            "epoch": Encoding::number(record.epoch),
            "members": Encoding::holders(&record.members, "member"),
            "certification": certification,
        });
        if let Some(key) = &record.group_key {
            shown["group_key"] = Encoding::group_key(key);
        }
        shown
    }

    fn admission(admission: &Admission) -> Value {
        let answer = match &admission.answer {
            CredentialAnswer::Admitted => Encoding::variant("Admitted", json!({})),
            CredentialAnswer::Refused(failure) => Encoding::variant("Refused", failure.clone()),
        };
        json!({
            "newcomer": Encoding::number(admission.newcomer),
            "epoch": Encoding::number(admission.epoch),
            "keys": Encoding::keys(&admission.keys),
            "backing": Self::backing(&admission.backing),
            "answer": answer,
        })
    }

    fn backing(backing: &Backing) -> Value {
        json!({
            "root": Encoding::variant(&backing.root, json!({})),
            "rule": backing.rule.clone(),
            "signers": Encoding::numbers(&backing.signers),
        })
    }

    // A claim kept (§5): its epoch, the claim -- its slot written only when
    // it has one -- and the signers behind it.
    fn verified_claim(kept: &VerifiedClaim) -> Value {
        let mut claim =
            json!({"kind": Encoding::number(kept.kind), "digest": Encoding::bytes(&kept.digest)});
        if let Some(slot) = kept.slot {
            claim["slot"] = Encoding::number(slot);
        }
        json!({"epoch": Encoding::number(kept.epoch), "claim": claim, "signers": Encoding::numbers(&kept.signers)})
    }
}
