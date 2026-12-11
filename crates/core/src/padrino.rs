// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;

use crate::command::Command;
use crate::origin::Origin;
use crate::receipt::Receipt;
use crate::registry::books::Books;
use crate::registry::clerk::Clerk;
use crate::traits::observer::Observer;
use crate::verification::capabilities::Capabilities;

// The one entry point (§3): every command answered by a receipt, numbered one
// more than the last whatever its output, and reported with it to the observer
// by the time it returns. The clerk does what each command says; this numbers
// the calls, sends each command to it, and tells the observer.
pub struct Padrino {
    clerk: Clerk,
    observer: Box<dyn Observer>,
}

impl Padrino {
    #[must_use]
    pub fn new(origin: Origin, capabilities: Capabilities, observer: Box<dyn Observer>) -> Self {
        let Origin::Fresh(fresh) = origin;
        Self {
            clerk: Clerk::new(
                Books::new(
                    fresh.instance,
                    fresh.retention,
                    fresh.admissions_bound,
                    fresh.ascending_epochs,
                    fresh.epochs_bound,
                ),
                capabilities,
            ),
            observer,
        }
    }

    #[must_use]
    pub fn process(&mut self, command: Command) -> Receipt {
        let number = self.clerk.count_call();
        let output = match &command {
            Command::TrustAuthority { authority, keys } => self.clerk.trust(*authority, keys),
            Command::FoundEpoch {
                epoch,
                members,
                group_key,
            } => self.clerk.found(*epoch, members, group_key.as_ref()),
            Command::CertifyEpoch {
                epoch,
                members,
                group_key,
                warrant,
            } => self
                .clerk
                .certify(*epoch, members, group_key.as_ref(), warrant),
            Command::PresentCredential {
                newcomer,
                keys,
                epoch,
                warrant,
            } => self.clerk.present(*newcomer, keys, *epoch, warrant),
            Command::RevokeMember { member } => self.clerk.revoke(*member),
            Command::VerifyClaim {
                epoch,
                claim,
                rule,
                evidence,
            } => self.clerk.verify(*epoch, claim, *rule, evidence),
            Command::VerifyAuthorityClaim {
                claim,
                rule,
                evidence,
            } => self.clerk.verify_authority(claim, *rule, evidence),
            Command::ShowEpoch { epoch } => self.clerk.show_epoch(*epoch),
            Command::ShowEquivocations { kind, slot } => {
                self.clerk.show_equivocations(*kind, *slot)
            }
            Command::CombineShares {
                epoch,
                claim,
                shares,
            } => self.clerk.combine(*epoch, claim, shares),
            Command::RecordTranscript {
                epoch,
                scheme,
                transcript,
            } => self.clerk.transcribe(*epoch, *scheme, transcript),
            Command::CheckDecryptionShares {
                epoch,
                ciphertext,
                shares,
            } => self.clerk.check_decryption(*epoch, ciphertext, shares),
            Command::ShowBooks => self.clerk.show_books(),
        };
        let receipt = Receipt { number, output };
        self.observer.observe(&command, &receipt);
        receipt
    }
}
