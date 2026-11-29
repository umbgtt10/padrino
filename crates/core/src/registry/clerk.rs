// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::key::Key;
use crate::member::Member;
use crate::output::Output;
use crate::registry::admission::Admission;
use crate::registry::backing::Backing;
use crate::registry::books::Books;
use crate::registry::certification::Certification;
use crate::registry::credential_answer::CredentialAnswer;
use crate::registry::epoch_record::EpochRecord;
use crate::rows::book_rows::BookRows;
use crate::rows::evidence_rows::EvidenceRows;
use crate::rows::form_rows::FormRows;
use crate::rows::signer_set::SignerSet;
use crate::verification::capabilities::Capabilities;
use crate::verification::statement::Statement;
use crate::warrants::claim::Claim;
use crate::warrants::evidence::Evidence;
use crate::warrants::warrant::Warrant;

// What each command does (§8 to §15): its rows in the matrix's order -- its
// form, then the books, then its evidence -- the first that applies giving the
// output, and the change the books take when the command takes effect. A
// rejection changes nothing, and neither does a failure, but a credential's,
// which is recorded as its answer (§11). Verifying and recording are one step
// (P1-ADR-VerifyAndRecordAreOneStep).
pub struct Clerk {
    books: Books,
    capabilities: Capabilities,
}

impl Clerk {
    #[must_use]
    pub fn new(books: Books, capabilities: Capabilities) -> Self {
        Self {
            books,
            capabilities,
        }
    }

    pub fn certify(&mut self, epoch: u64, members: &[Member], warrant: &Warrant) -> Output {
        let checked = FormRows::members(members)
            .and_then(|()| FormRows::evidence(&warrant.evidence))
            .and_then(|()| BookRows::new(&self.books).certifying(epoch, warrant.root, members))
            .map_err(Output::CommandRejected)
            .and_then(|set| {
                self.evidence_rows()
                    .check(
                        &warrant.evidence,
                        set,
                        &Statement::epoch_set(epoch, members),
                    )
                    .map_err(Output::EvidenceFailed)
            });
        match checked {
            Ok(signers) => {
                self.books.hold(EpochRecord {
                    epoch,
                    members: members.to_vec(),
                    certification: Certification::Certified(Backing {
                        root: warrant.root,
                        rule: warrant.rule,
                        signers,
                    }),
                });
                Output::EpochCertified
            }
            Err(output) => output,
        }
    }

    pub fn count_call(&mut self) -> u64 {
        self.books.count_call()
    }

    pub fn found(&mut self, epoch: u64, members: &[Member]) -> Output {
        if let Err(rejection) =
            FormRows::members(members).and_then(|()| BookRows::new(&self.books).founding(members))
        {
            return Output::CommandRejected(rejection);
        }
        self.books.hold(EpochRecord {
            epoch,
            members: members.to_vec(),
            certification: Certification::Founded,
        });
        Output::EpochFounded
    }

    pub fn present(
        &mut self,
        newcomer: u64,
        keys: &[Key],
        epoch: u64,
        warrant: &Warrant,
    ) -> Output {
        let asked = FormRows::keys(keys)
            .and_then(|()| FormRows::evidence(&warrant.evidence))
            .and_then(|()| BookRows::new(&self.books).presenting(epoch, newcomer, warrant.root));
        let checked = match asked {
            Ok(set) => self.evidence_rows().check(
                &warrant.evidence,
                set,
                &Statement::credential(epoch, newcomer, keys),
            ),
            Err(rejection) => return Output::CommandRejected(rejection),
        };
        let (answer, output) = match checked {
            Ok(_) => (CredentialAnswer::Admitted, Output::NewcomerAdmitted),
            Err(failure) => (
                CredentialAnswer::Refused(failure),
                Output::EvidenceFailed(failure),
            ),
        };
        self.books.record(Admission {
            newcomer,
            epoch,
            keys: keys.to_vec(),
            backing: Backing {
                root: warrant.root,
                rule: warrant.rule,
                signers: Self::named(&warrant.evidence),
            },
            answer,
        });
        output
    }

    pub fn revoke(&mut self, member: u64) -> Output {
        if let Err(rejection) = BookRows::new(&self.books).revoking(member) {
            return Output::CommandRejected(rejection);
        }
        self.books.revoke(member);
        Output::MemberRevoked
    }

    #[must_use]
    pub fn show_books(&self) -> Output {
        Output::BooksShown {
            checkpoint: self.books.checkpoint(),
        }
    }

    #[must_use]
    pub fn show_epoch(&self, epoch: u64) -> Output {
        match BookRows::new(&self.books).held(epoch) {
            Ok(record) => Output::EpochShown {
                record: record.clone(),
            },
            Err(rejection) => Output::CommandRejected(rejection),
        }
    }

    pub fn trust(&mut self, authority: u64, keys: &[Key]) -> Output {
        if let Err(rejection) =
            FormRows::keys(keys).and_then(|()| BookRows::new(&self.books).trusting(authority))
        {
            return Output::CommandRejected(rejection);
        }
        self.books.trust(Member {
            id: authority,
            keys: keys.to_vec(),
        });
        Output::AuthorityTrusted
    }

    #[must_use]
    pub fn verify(&self, epoch: u64, claim: &Claim, evidence: &Evidence) -> Output {
        let checked = FormRows::evidence(evidence)
            .and_then(|()| BookRows::new(&self.books).held(epoch))
            .map_err(Output::CommandRejected)
            .and_then(|record| {
                self.evidence_rows()
                    .check(evidence, SignerSet::Epoch(record), &Statement::claim(claim))
                    .map_err(Output::EvidenceFailed)
            });
        match checked {
            Ok(signers) => Output::ClaimHeld { signers },
            Err(output) => output,
        }
    }

    fn evidence_rows(&self) -> EvidenceRows<'_> {
        EvidenceRows::new(&self.books, &self.capabilities)
    }

    // The signers a credential's evidence names, whatever its answer.
    fn named(evidence: &Evidence) -> Vec<u64> {
        let Evidence::Individual { signatures } = evidence;
        signatures
            .iter()
            .map(|signature| signature.signer)
            .collect()
    }
}
