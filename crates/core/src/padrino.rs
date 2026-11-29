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
// the calls, sends each command to it, and tells the observer. A claim's rule
// in 0.2.0 is AnyMember, met by any evidence asked of: evidence with no
// signature is rejected before it is checked.
pub struct Padrino {
    clerk: Clerk,
    observer: Box<dyn Observer>,
}

impl Padrino {
    #[must_use]
    pub fn new(origin: Origin, capabilities: Capabilities, observer: Box<dyn Observer>) -> Self {
        let Origin::Fresh(fresh) = origin;
        Self {
            clerk: Clerk::new(Books::new(fresh.instance), capabilities),
            observer,
        }
    }

    #[must_use]
    pub fn process(&mut self, command: Command) -> Receipt {
        let number = self.clerk.count_call();
        let output = match &command {
            Command::TrustAuthority { authority, keys } => self.clerk.trust(*authority, keys),
            Command::FoundEpoch { epoch, members } => self.clerk.found(*epoch, members),
            Command::CertifyEpoch {
                epoch,
                members,
                warrant,
            } => self.clerk.certify(*epoch, members, warrant),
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
                rule: _,
                evidence,
            } => self.clerk.verify(*epoch, claim, evidence),
            Command::ShowEpoch { epoch } => self.clerk.show_epoch(*epoch),
            Command::ShowBooks => self.clerk.show_books(),
        };
        let receipt = Receipt { number, output };
        self.observer.observe(&command, &receipt);
        receipt
    }
}
