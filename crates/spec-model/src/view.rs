// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;
use serde_json::Value;
use serde_json::json;

use crate::admission::Admission;
use crate::backing::Backing;
use crate::certification::Certification;
use crate::credential_answer::CredentialAnswer;
use crate::encoding::Encoding;
use crate::epoch_record::EpochRecord;
use crate::instance_state::InstanceState;

// What an instance shows of its books, in the specification's encoding and
// canonical order (§1): epochs ascending, admissions in the order presented,
// the rest as the encoding orders them.
pub struct View;

impl View {
    // The checkpoint (§15).
    #[must_use]
    pub fn checkpoint(state: &InstanceState) -> Value {
        let mut epochs: Vec<&EpochRecord> = state.epochs.iter().collect();
        epochs.sort_by_key(|record| record.epoch);
        json!({
            "instance": {
                "node": Encoding::number(state.node),
                "incarnation": Encoding::number(state.incarnation),
            },
            "authorities": Encoding::holders(&state.authorities, "authority"),
            "epochs": epochs.into_iter().map(Self::epoch_record).collect::<Vec<Value>>(),
            "admissions": state.admissions.iter().map(Self::admission).collect::<Vec<Value>>(),
            "revoked": Encoding::numbers(&state.revoked),
            "next_receipt": Encoding::number(state.next_receipt),
        })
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
        json!({
            "epoch": Encoding::number(record.epoch),
            "members": Encoding::holders(&record.members, "member"),
            "certification": certification,
        })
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
            "rule": Encoding::variant(&backing.rule, json!({})),
            "signers": Encoding::numbers(&backing.signers),
        })
    }
}
