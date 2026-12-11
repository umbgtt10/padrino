// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::failure::Failure;
use crate::key::Key;
use crate::member::Member;
use crate::output::Output;
use crate::registry::admission::Admission;
use crate::registry::backing::Backing;
use crate::registry::books::Books;
use crate::registry::certification::Certification;
use crate::registry::credential_answer::CredentialAnswer;
use crate::registry::epoch_record::EpochRecord;
use crate::registry::group_key::GroupKey;
use crate::registry::verified_claim::VerifiedClaim;
use crate::rows::book_rows::BookRows;
use crate::rows::evidence_rows::EvidenceRows;
use crate::rows::form_rows::FormRows;
use crate::rows::share_rows::ShareRows;
use crate::rows::signer_set::SignerSet;
use crate::rows::transcript_rows::TranscriptRows;
use crate::verification::capabilities::Capabilities;
use crate::verification::statement::Statement;
use crate::warrants::claim::Claim;
use crate::warrants::evidence::Evidence;
use crate::warrants::rule::Rule;
use crate::warrants::share::Share;
use crate::warrants::warrant::Warrant;

// What each command does (§8 to §15): its rows in the matrix's order -- its
// form, then the books, then its evidence -- the first that applies giving the
// output, and the change the books take when the command takes effect. A
// rejection changes nothing, and neither does a failure, but a credential's,
// which is recorded as its answer (§11). Verifying and recording are one step
// (P1-ADR-VerifyAndRecordAreOneStep). The evidence's check asks its rule; a
// claim held is kept, and its evidence seen again is not verified again; shares
// are checked and combined, and decryption shares checked, changing nothing
// (§13); a transcript's group key is held for the next epoch, whose
// certification takes it unless it brings its own (§10).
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

    pub fn certify(
        &mut self,
        epoch: u64,
        members: &[Member],
        group_key: Option<&GroupKey>,
        warrant: &Warrant,
    ) -> Output {
        let asked = FormRows::members(members)
            .and_then(|()| FormRows::evidence(&warrant.evidence))
            .and_then(|()| {
                BookRows::new(&self.books).certifying(epoch, warrant.root, members, group_key)
            });
        let set = match asked {
            Ok(set) => set,
            Err(rejection) => return Output::CommandRejected(rejection),
        };
        let group_key = group_key.or(self.books.pending(epoch)).cloned();
        let checked = self.evidence_rows().check(
            &warrant.evidence,
            warrant.rule,
            set,
            &Statement::epoch_set(epoch, members, group_key.as_ref()),
            false,
        );
        match checked {
            Ok(signers) => {
                self.books.hold(EpochRecord {
                    epoch,
                    members: members.to_vec(),
                    group_key,
                    certification: Certification::Certified(Backing {
                        root: warrant.root,
                        rule: warrant.rule,
                        signers,
                    }),
                });
                Output::EpochCertified
            }
            Err(failure) => Output::EvidenceFailed(failure),
        }
    }

    #[must_use]
    pub fn check_decryption(&self, epoch: u64, ciphertext: &[u8], shares: &[Share]) -> Output {
        self.shared(epoch, shares, |rows, record| {
            rows.decrypted(record, ciphertext, shares)
                .map(|signers| Output::DecryptionSharesChecked { signers })
        })
    }

    pub fn combine(&self, epoch: u64, claim: &Claim, shares: &[Share]) -> Output {
        let statement = Statement::claim(claim);
        self.shared(epoch, shares, |rows, record| {
            rows.combined(record, &statement, shares)
                .map(|signature| Output::SharesCombined { signature })
        })
    }

    pub fn count_call(&mut self) -> u64 {
        self.books.count_call()
    }

    pub fn found(
        &mut self,
        epoch: u64,
        members: &[Member],
        group_key: Option<&GroupKey>,
    ) -> Output {
        if let Err(rejection) =
            FormRows::members(members).and_then(|()| BookRows::new(&self.books).founding(members))
        {
            return Output::CommandRejected(rejection);
        }
        self.books.hold(EpochRecord {
            epoch,
            members: members.to_vec(),
            group_key: group_key.cloned(),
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
                warrant.rule,
                set,
                &Statement::credential(epoch, newcomer, keys),
                false,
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

    #[must_use]
    pub fn show_equivocations(&self, kind: u64, slot: u64) -> Output {
        Output::EquivocationsShown {
            equivocations: self.books.equivocations(kind, slot),
        }
    }

    pub fn transcribe(&mut self, epoch: u64, scheme: u64, transcript: &[u8]) -> Output {
        let record = match BookRows::new(&self.books).transcribing(epoch) {
            Ok(record) => record,
            Err(rejection) => return Output::CommandRejected(rejection),
        };
        match TranscriptRows::new(&self.books, &self.capabilities)
            .yielded(record, scheme, transcript)
        {
            Ok(group_key) => {
                self.books.transcribe(epoch, group_key.clone());
                Output::TranscriptRecorded { group_key }
            }
            Err(failure) => Output::EvidenceFailed(failure),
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

    pub fn verify(&mut self, epoch: u64, claim: &Claim, rule: Rule, evidence: &Evidence) -> Output {
        let asked =
            FormRows::evidence(evidence).and_then(|()| BookRows::new(&self.books).held(epoch));
        let record = match asked {
            Ok(record) => record,
            Err(rejection) => return Output::CommandRejected(rejection),
        };
        let seen = self.books.seen(epoch, claim, evidence);
        let checked = self.evidence_rows().check(
            evidence,
            rule,
            SignerSet::Epoch(record),
            &Statement::claim(claim),
            seen,
        );
        match checked {
            Ok(signers) => {
                if self.books.retains() {
                    self.books.keep(
                        VerifiedClaim {
                            epoch,
                            claim: claim.clone(),
                            signers: signers.clone(),
                        },
                        evidence,
                    );
                }
                Output::ClaimHeld { signers }
            }
            Err(failure) => Output::EvidenceFailed(failure),
        }
    }

    // A claim on the authorities' word (§13): its evidence's form, then the
    // evidence against the authorities; kept nowhere, as no epoch's.
    pub fn verify_authority(&self, claim: &Claim, rule: Rule, evidence: &Evidence) -> Output {
        if let Err(rejection) = FormRows::evidence(evidence) {
            return Output::CommandRejected(rejection);
        }
        let checked = self.evidence_rows().check(
            evidence,
            rule,
            SignerSet::Authorities,
            &Statement::claim(claim),
            false,
        );
        match checked {
            Ok(signers) => Output::ClaimHeld { signers },
            Err(failure) => Output::EvidenceFailed(failure),
        }
    }

    fn evidence_rows(&self) -> EvidenceRows<'_> {
        EvidenceRows::new(&self.books, &self.capabilities)
    }

    // The signers a credential's evidence names, whatever its answer: none for
    // a threshold signature.
    fn named(evidence: &Evidence) -> Vec<u64> {
        match evidence {
            Evidence::Individual { signatures } => signatures
                .iter()
                .map(|signature| signature.signer)
                .collect(),
            Evidence::Aggregate { signers, .. } => signers.clone(),
            Evidence::Threshold { .. } => Vec::new(),
        }
    }

    // Members' shares asked of an epoch: their form, then the books, then
    // what the share rows decide of them.
    fn shared(
        &self,
        epoch: u64,
        shares: &[Share],
        decided: impl FnOnce(&ShareRows, &EpochRecord) -> Result<Output, Failure>,
    ) -> Output {
        match FormRows::shares(shares).and_then(|()| BookRows::new(&self.books).held(epoch)) {
            Ok(record) => decided(&ShareRows::new(&self.books, &self.capabilities), record)
                .unwrap_or_else(Output::EvidenceFailed),
            Err(rejection) => Output::CommandRejected(rejection),
        }
    }
}
