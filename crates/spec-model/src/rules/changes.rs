// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::string::String;
use serde_json::Value;

use crate::admission::Admission;
use crate::backing::Backing;
use crate::call::Call;
use crate::certification::Certification;
use crate::credential_answer::CredentialAnswer;
use crate::epoch_record::EpochRecord;
use crate::instance_state::InstanceState;

// The change a row makes to the books (§8 to §12), applied to the books given:
// an authority trusted; an epoch held, founded or certified with its warrant's
// backing; a credential recorded after those before it, admitted, or refused
// with the failure its evidence met (§11); a member revoked. Every other row
// changes nothing -- a rejection, a query, any other command's failure. The
// books keep what the command gave, in its order: the view writes the
// canonical order (§1).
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
            ("epoch-founded", _) => after
                .epochs
                .push(Self::record(call, Certification::Founded)),
            ("epoch-certified", _) => after.epochs.push(Self::record(
                call,
                Certification::Certified(Self::backing(call)),
            )),
            ("newcomer-admitted", _) => after
                .admissions
                .push(Self::admission(call, CredentialAnswer::Admitted)),
            (_, Some(failure)) => after.admissions.push(Self::admission(
                call,
                CredentialAnswer::Refused(failure.clone()),
            )),
            ("member-revoked", _) => after.revoked.push(call.number("member")),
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
            rule: String::from(call.rule()),
            signers: call
                .signatures()
                .iter()
                .map(|signature| signature.signer)
                .collect(),
        }
    }

    fn record(call: &Call, certification: Certification) -> EpochRecord {
        EpochRecord {
            epoch: call.number("epoch"),
            members: call.holders(),
            certification,
        }
    }
}
