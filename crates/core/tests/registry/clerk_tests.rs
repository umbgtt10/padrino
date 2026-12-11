// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::toy_groups::ToyGroups;
use crate::support::toy_signature::ToySignature;
use crate::support::toy_singles::ToySingles;
use crate::support::toy_transcript::ToyTranscript;
use padrino::failure::Failure;
use padrino::instance_id::InstanceId;
use padrino::key::Key;
use padrino::member::Member;
use padrino::output::Output;
use padrino::registry::admission::Admission;
use padrino::registry::backing::Backing;
use padrino::registry::books::Books;
use padrino::registry::certification::Certification;
use padrino::registry::checkpoint::Checkpoint;
use padrino::registry::clerk::Clerk;
use padrino::registry::credential_answer::CredentialAnswer;
use padrino::registry::epoch_record::EpochRecord;
use padrino::registry::equivocation::Equivocation;
use padrino::registry::group_key::GroupKey;
use padrino::registry::transcript::Transcript;
use padrino::registry::verified_book::VerifiedBook;
use padrino::registry::verified_claim::VerifiedClaim;
use padrino::rejection::Rejection;
use padrino::verification::capabilities::Capabilities;
use padrino::verification::statement::Statement;
use padrino::warrants::claim::Claim;
use padrino::warrants::evidence::Evidence;
use padrino::warrants::root::Root;
use padrino::warrants::rule::Rule;
use padrino::warrants::share::Share;
use padrino::warrants::signature::Signature;
use padrino::warrants::warrant::Warrant;
use std::cell::Cell;
use std::rc::Rc;

const INSTANCE: InstanceId = InstanceId {
    node: 1,
    incarnation: 1,
};

fn claim() -> Claim {
    Claim {
        kind: 7,
        digest: vec![0xab, 0xcd],
        slot: None,
    }
}

fn clerk() -> Clerk {
    Clerk::new(
        Books::new(INSTANCE, None, None, false, None),
        Capabilities {
            singles: vec![Box::new(ToySingles::new(1, Rc::new(Cell::new(0))))],
            batches: vec![],
            aggregates: vec![],
            thresholds: vec![],
            generations: vec![],
            decryptions: vec![],
        },
    )
}

fn evidence(signatures: Vec<Signature>) -> Evidence {
    Evidence::Individual { signatures }
}

fn forged(signer: u64) -> Signature {
    Signature {
        signer,
        scheme: 1,
        bytes: vec![],
    }
}

// A clerk whose books hold epoch 1, founded with members 2 and 3.
fn founded() -> Clerk {
    let mut clerk = clerk();
    clerk.found(1, &[holder(2), holder(3)], None);
    clerk
}

fn genuine(signer: u64, statement: &[u8]) -> Signature {
    Signature {
        signer,
        scheme: 1,
        bytes: ToySignature::of(&key_bytes(signer), statement),
    }
}

// A holder with one key, in scheme 1, its bytes its id repeated.
fn group() -> GroupKey {
    GroupKey {
        scheme: 1,
        bytes: vec![0x9a],
        threshold: 2,
    }
}

// A clerk with the toy scheme for every shape in scheme 1, its books holding
// epoch 1, founded with members 2 and 3 and the group key.
fn grouped() -> Clerk {
    let mut clerk = Clerk::new(
        Books::new(INSTANCE, None, None, false, None),
        Capabilities {
            singles: vec![Box::new(ToySingles::new(1, Rc::new(Cell::new(0))))],
            batches: vec![],
            aggregates: vec![Box::new(ToyGroups::new(1))],
            thresholds: vec![Box::new(ToyGroups::new(1))],
            generations: vec![Box::new(ToyGroups::new(1))],
            decryptions: vec![Box::new(ToyGroups::new(1))],
        },
    );
    let _ = clerk.found(1, &[holder(2), holder(3)], Some(&group()));
    clerk
}

fn holder(id: u64) -> Member {
    Member {
        id,
        keys: vec![Key {
            scheme: 1,
            bytes: key_bytes(id),
        }],
    }
}

// A clerk keeping verified claims under the retention given, its books holding
// epoch 1, founded with members 2 and 3, its capability counting what it is
// asked.
fn keeping(retention: u64, asked: &Rc<Cell<usize>>) -> Clerk {
    let mut clerk = Clerk::new(
        Books::new(INSTANCE, Some(retention), None, false, None),
        Capabilities {
            singles: vec![Box::new(ToySingles::new(1, Rc::clone(asked)))],
            batches: vec![],
            aggregates: vec![],
            thresholds: vec![],
            generations: vec![],
            decryptions: vec![],
        },
    );
    let _ = clerk.found(1, &[holder(2), holder(3)], None);
    clerk
}

fn key_bytes(id: u64) -> Vec<u8> {
    vec![u8::try_from(id * 0x11).expect("a small id")]
}

// The toy transcript of members 2 and 3 yielding the group key given.
fn transcript(group_key: &GroupKey) -> Vec<u8> {
    ToyTranscript::of(
        &[&key_bytes(2), &key_bytes(3)],
        &group_key.bytes,
        group_key.threshold,
    )
}

fn warrant(root: Root, signatures: Vec<Signature>) -> Warrant {
    Warrant {
        root,
        rule: Rule::AnyMember,
        evidence: evidence(signatures),
    }
}

#[test]
fn certify_answers_its_form_before_the_books() {
    // Arrange
    let mut clerk = founded();

    // Act
    let output = clerk.certify(5, &[], None, &warrant(Root::Chain, vec![forged(2)]));

    // Assert
    assert_eq!(output, Output::CommandRejected(Rejection::NoMembers));
}

#[test]
fn certify_answers_the_books_before_the_evidence() {
    // Arrange
    let mut clerk = founded();

    // Act
    let output = clerk.certify(
        5,
        &[holder(4)],
        None,
        &warrant(Root::Chain, vec![forged(9)]),
    );

    // Assert
    assert_eq!(
        output,
        Output::CommandRejected(Rejection::NotTheNextEpoch { latest: 1 })
    );
}

#[test]
fn certify_bringing_another_group_key_than_a_transcript_s_is_rejected() {
    // Arrange
    let mut clerk = grouped();
    let pending = GroupKey {
        bytes: vec![0x9b],
        ..group()
    };
    let _ = clerk.transcribe(2, 1, &transcript(&pending));
    let statement = Statement::epoch_set(2, &[holder(3)], Some(&group()));

    // Act
    let output = clerk.certify(
        2,
        &[holder(3)],
        Some(&group()),
        &warrant(Root::Chain, vec![genuine(2, &statement)]),
    );

    // Assert
    assert_eq!(
        output,
        Output::CommandRejected(Rejection::GroupKeyContested)
    );
}

#[test]
fn certify_bringing_no_group_key_takes_the_one_a_transcript_holds_for_the_epoch() {
    // Arrange
    let mut clerk = grouped();
    let pending = GroupKey {
        bytes: vec![0x9b],
        ..group()
    };
    let _ = clerk.transcribe(2, 1, &transcript(&pending));
    let statement = Statement::epoch_set(2, &[holder(3)], Some(&pending));

    // Act
    let output = clerk.certify(
        2,
        &[holder(3)],
        None,
        &warrant(Root::Chain, vec![genuine(2, &statement)]),
    );

    // Assert
    let Output::BooksShown { checkpoint } = clerk.show_books() else {
        panic!("the books shown");
    };
    assert_eq!(
        (
            output,
            checkpoint.epochs[1].group_key.clone(),
            checkpoint.transcripts
        ),
        (Output::EpochCertified, Some(pending), vec![])
    );
}

#[test]
fn certify_by_a_threshold_signature_holds_the_epoch_and_its_group_key_backed_by_no_signer() {
    // Arrange
    let mut clerk = grouped();
    let members = [holder(4)];
    let next = GroupKey {
        scheme: 1,
        bytes: vec![0x9b],
        threshold: 1,
    };
    let statement = Statement::epoch_set(2, &members, Some(&next));
    let warrant = Warrant {
        root: Root::Chain,
        rule: Rule::AnyMember,
        evidence: Evidence::Threshold {
            signature: ToySignature::of(&group().bytes, &statement),
        },
    };

    // Act
    let output = clerk.certify(2, &members, Some(&next), &warrant);

    // Assert
    assert_eq!(output, Output::EpochCertified);
    assert_eq!(
        clerk.show_epoch(2),
        Output::EpochShown {
            record: EpochRecord {
                epoch: 2,
                members: vec![holder(4)],
                group_key: Some(next),
                certification: Certification::Certified(Backing {
                    root: Root::Chain,
                    rule: Rule::AnyMember,
                    signers: vec![],
                }),
            }
        }
    );
}

#[test]
fn certify_holds_an_epoch_its_evidence_warrants_with_its_backing() {
    // Arrange
    let mut clerk = founded();
    let members = [holder(4)];
    let statement = Statement::epoch_set(2, &members, None);
    let signatures = vec![genuine(3, &statement), genuine(2, &statement)];

    // Act
    let output = clerk.certify(2, &members, None, &warrant(Root::Chain, signatures));

    // Assert
    assert_eq!(output, Output::EpochCertified);
    assert_eq!(
        clerk.show_epoch(2),
        Output::EpochShown {
            record: EpochRecord {
                epoch: 2,
                members: vec![holder(4)],
                group_key: None,
                certification: Certification::Certified(Backing {
                    root: Root::Chain,
                    rule: Rule::AnyMember,
                    signers: vec![2, 3],
                }),
            }
        }
    );
}

#[test]
fn certify_holds_an_epoch_its_quorum_warrants_and_nothing_one_short() {
    // Arrange
    let (mut warranted, mut short) = (founded(), founded());
    let members = [holder(4)];
    let statement = Statement::epoch_set(2, &members, None);
    let quorum = |signers: u64| Warrant {
        root: Root::Chain,
        rule: Rule::AtLeast { signers },
        evidence: evidence(vec![genuine(2, &statement), genuine(3, &statement)]),
    };

    // Act
    let outputs = [
        warranted.certify(2, &members, None, &quorum(2)),
        short.certify(2, &members, None, &quorum(3)),
    ];

    // Assert
    assert_eq!(
        outputs,
        [
            Output::EpochCertified,
            Output::EvidenceFailed(Failure::RuleNotMet { signers: 2 })
        ]
    );
    assert_eq!(
        short.show_epoch(2),
        Output::CommandRejected(Rejection::EpochNotHeld)
    );
}

#[test]
fn certify_holds_nothing_when_the_evidence_fails() {
    // Arrange
    let mut clerk = founded();

    // Act
    let output = clerk.certify(
        2,
        &[holder(4)],
        None,
        &warrant(Root::Chain, vec![forged(2)]),
    );

    // Assert
    assert_eq!(
        output,
        Output::EvidenceFailed(Failure::SignatureInvalid { signer: 2 })
    );
    assert_eq!(
        clerk.show_epoch(2),
        Output::CommandRejected(Rejection::EpochNotHeld)
    );
}

#[test]
fn check_decryption_answers_its_form_and_books_before_the_shares() {
    // Arrange
    let clerk = grouped();
    let share = |signer: u64| Share {
        signer,
        bytes: vec![],
    };

    // Act
    let outputs = [
        clerk.check_decryption(1, b"ciphertext", &[]),
        clerk.check_decryption(1, b"ciphertext", &[share(3), share(3)]),
        clerk.check_decryption(9, b"ciphertext", &[share(2)]),
    ];

    // Assert
    assert_eq!(
        outputs,
        [
            Output::CommandRejected(Rejection::NoSignatures),
            Output::CommandRejected(Rejection::RepeatedSigner { signer: 3 }),
            Output::CommandRejected(Rejection::EpochNotHeld),
        ]
    );
}

#[test]
fn check_decryption_of_enough_genuine_shares_answers_their_signers() {
    // Arrange
    let clerk = grouped();
    let shares = [3, 2].map(|signer| Share {
        signer,
        bytes: ToySignature::of(&key_bytes(signer), b"ciphertext"),
    });

    // Act
    let outputs = [
        clerk.check_decryption(1, b"ciphertext", &shares),
        clerk.check_decryption(1, b"ciphertext", &shares[..1]),
    ];

    // Assert
    assert_eq!(
        outputs,
        [
            Output::DecryptionSharesChecked {
                signers: vec![2, 3]
            },
            Output::EvidenceFailed(Failure::RuleNotMet { signers: 1 }),
        ]
    );
}

#[test]
fn combine_answers_its_form_and_books_before_the_shares() {
    // Arrange
    let clerk = grouped();
    let share = |signer: u64| Share {
        signer,
        bytes: vec![],
    };

    // Act
    let outputs = [
        clerk.combine(1, &claim(), &[]),
        clerk.combine(1, &claim(), &[share(2), share(2)]),
        clerk.combine(9, &claim(), &[share(2)]),
    ];

    // Assert
    assert_eq!(
        outputs,
        [
            Output::CommandRejected(Rejection::NoSignatures),
            Output::CommandRejected(Rejection::RepeatedSigner { signer: 2 }),
            Output::CommandRejected(Rejection::EpochNotHeld),
        ]
    );
}

#[test]
fn combine_of_enough_genuine_shares_answers_the_signature_they_combine_to() {
    // Arrange
    let clerk = grouped();
    let statement = Statement::claim(&claim());
    let shares = [3, 2].map(|signer| Share {
        signer,
        bytes: ToySignature::of(&key_bytes(signer), &statement),
    });

    // Act
    let output = clerk.combine(1, &claim(), &shares);

    // Assert
    assert_eq!(
        output,
        Output::SharesCombined {
            signature: ToySignature::of(&group().bytes, &statement)
        }
    );
}

#[test]
fn count_call_numbers_each_call_one_more_than_the_last() {
    // Arrange
    let mut clerk = clerk();

    // Act
    let numbers = [clerk.count_call(), clerk.count_call()];

    // Assert
    assert_eq!(numbers, [1, 2]);
}

#[test]
fn found_answers_its_form_before_the_books() {
    // Arrange
    let mut clerk = founded();

    // Act
    let output = clerk.found(1, &[holder(4), holder(4)], None);

    // Assert
    assert_eq!(
        output,
        Output::CommandRejected(Rejection::RepeatedMember { member: 4 })
    );
}

#[test]
fn found_holds_the_epoch_founded_once() {
    // Arrange
    let mut clerk = clerk();

    // Act
    let outputs = [
        clerk.found(1, &[holder(2)], None),
        clerk.found(2, &[holder(2)], None),
    ];

    // Assert
    assert_eq!(
        outputs,
        [
            Output::EpochFounded,
            Output::CommandRejected(Rejection::AlreadyFounded)
        ]
    );
    assert_eq!(
        clerk.show_epoch(1),
        Output::EpochShown {
            record: EpochRecord {
                epoch: 1,
                members: vec![holder(2)],
                group_key: None,
                certification: Certification::Founded,
            }
        }
    );
}

#[test]
fn found_with_a_group_key_holds_it() {
    // Arrange & Act
    let clerk = grouped();

    // Assert
    let Output::EpochShown { record } = clerk.show_epoch(1) else {
        panic!("the epoch shown");
    };
    assert_eq!(record.group_key, Some(group()));
}

#[test]
fn present_records_a_credential_its_evidence_warrants_as_admitted() {
    // Arrange
    let mut clerk = founded();
    let keys = holder(4).keys;
    let statement = Statement::credential(1, 4, &keys);

    // Act
    let output = clerk.present(
        4,
        &keys,
        1,
        &warrant(Root::Chain, vec![genuine(2, &statement)]),
    );

    // Assert
    assert_eq!(output, Output::NewcomerAdmitted);
    let Output::BooksShown { checkpoint } = clerk.show_books() else {
        panic!("the books shown");
    };
    assert_eq!(
        checkpoint.admissions,
        [Admission {
            newcomer: 4,
            epoch: 1,
            keys,
            backing: Backing {
                root: Root::Chain,
                rule: Rule::AnyMember,
                signers: vec![2],
            },
            answer: CredentialAnswer::Admitted,
        }]
    );
}

#[test]
fn present_records_a_credential_whose_evidence_fails_as_refused() {
    // Arrange
    let mut clerk = founded();

    // Act
    let output = clerk.present(4, &[], 1, &warrant(Root::Chain, vec![forged(5), forged(2)]));

    // Assert
    assert_eq!(
        output,
        Output::EvidenceFailed(Failure::UnknownSigner { signer: 5 })
    );
    let Output::BooksShown { checkpoint } = clerk.show_books() else {
        panic!("the books shown");
    };
    assert_eq!(
        checkpoint.admissions,
        [Admission {
            newcomer: 4,
            epoch: 1,
            keys: vec![],
            backing: Backing {
                root: Root::Chain,
                rule: Rule::AnyMember,
                signers: vec![2, 5],
            },
            answer: CredentialAnswer::Refused(Failure::UnknownSigner { signer: 5 }),
        }]
    );
}

#[test]
fn present_records_an_aggregate_s_credential_backed_by_the_signers_it_names() {
    // Arrange
    let mut clerk = grouped();
    let aggregate = Warrant {
        root: Root::Chain,
        rule: Rule::AnyMember,
        evidence: Evidence::Aggregate {
            scheme: 1,
            signers: vec![3, 2],
            signature: vec![0x00],
        },
    };

    // Act
    let output = clerk.present(4, &[], 1, &aggregate);

    // Assert
    assert_eq!(output, Output::EvidenceFailed(Failure::AggregateInvalid));
    let Output::BooksShown { checkpoint } = clerk.show_books() else {
        panic!("the books shown");
    };
    assert_eq!(checkpoint.admissions[0].backing.signers, [2, 3]);
}

#[test]
fn present_records_nothing_of_a_credential_rejected() {
    // Arrange
    let mut clerk = founded();

    // Act
    let output = clerk.present(4, &[], 9, &warrant(Root::Chain, vec![forged(2)]));

    // Assert
    assert_eq!(output, Output::CommandRejected(Rejection::EpochNotHeld));
    let Output::BooksShown { checkpoint } = clerk.show_books() else {
        panic!("the books shown");
    };
    assert_eq!(checkpoint.admissions, []);
}

#[test]
fn revoke_revokes_a_member_once() {
    // Arrange
    let mut clerk = clerk();

    // Act
    let outputs = [clerk.revoke(3), clerk.revoke(3)];

    // Assert
    assert_eq!(
        outputs,
        [
            Output::MemberRevoked,
            Output::CommandRejected(Rejection::AlreadyRevoked)
        ]
    );
}

#[test]
fn show_books_answers_the_checkpoint() {
    // Arrange
    let mut clerk = clerk();
    clerk.revoke(3);
    clerk.count_call();

    // Act
    let output = clerk.show_books();

    // Assert
    assert_eq!(
        output,
        Output::BooksShown {
            checkpoint: Checkpoint {
                instance: INSTANCE,
                authorities: vec![],
                epochs: vec![],
                admissions: vec![],
                admissions_bound: None,
                ascending_epochs: false,
                epochs_bound: None,
                revoked: vec![3],
                verified: None,
                transcripts: vec![],
                next_receipt: 2,
            }
        }
    );
}

#[test]
fn show_epoch_of_an_epoch_not_held_is_rejected() {
    // Arrange
    let clerk = founded();

    // Act
    let output = clerk.show_epoch(2);

    // Assert
    assert_eq!(output, Output::CommandRejected(Rejection::EpochNotHeld));
}

#[test]
fn show_equivocations_names_a_signer_behind_two_digests_in_one_slot() {
    // Arrange
    let mut clerk = keeping(4, &Rc::new(Cell::new(0)));
    for digest in [0xbb, 0xaa] {
        let claim = Claim {
            kind: 7,
            digest: vec![digest],
            slot: Some(9),
        };
        let statement = Statement::claim(&claim);
        let _ = clerk.verify(
            1,
            &claim,
            Rule::AnyMember,
            &evidence(vec![genuine(2, &statement)]),
        );
    }

    // Act
    let outputs = [
        clerk.show_equivocations(7, 9),
        clerk.show_equivocations(7, 8),
    ];

    // Assert
    assert_eq!(
        outputs,
        [
            Output::EquivocationsShown {
                equivocations: vec![Equivocation {
                    signer: 2,
                    digests: vec![vec![0xaa], vec![0xbb]],
                }]
            },
            Output::EquivocationsShown {
                equivocations: vec![]
            },
        ]
    );
}

#[test]
fn transcribe_answers_the_books_before_the_transcript() {
    // Arrange
    let mut empty = clerk();
    let mut clerk = grouped();

    // Act
    let outputs = [
        empty.transcribe(1, 1, &[]),
        clerk.transcribe(3, 1, &[]),
        clerk.transcribe(2, 1, &[]),
    ];

    // Assert
    assert_eq!(
        outputs,
        [
            Output::CommandRejected(Rejection::NoPrecedingEpoch),
            Output::CommandRejected(Rejection::NotTheNextEpoch { latest: 1 }),
            Output::EvidenceFailed(Failure::TranscriptInvalid),
        ]
    );
}

#[test]
fn transcribe_holds_the_group_key_a_transcript_yields_for_the_next_epoch_once() {
    // Arrange
    let mut clerk = grouped();

    // Act
    let outputs = [
        clerk.transcribe(2, 1, &transcript(&group())),
        clerk.transcribe(2, 1, &transcript(&group())),
    ];

    // Assert
    let Output::BooksShown { checkpoint } = clerk.show_books() else {
        panic!("the books shown");
    };
    assert_eq!(
        (outputs, checkpoint.transcripts),
        (
            [
                Output::TranscriptRecorded { group_key: group() },
                Output::CommandRejected(Rejection::TranscriptAlreadyRecorded),
            ],
            vec![Transcript {
                epoch: 2,
                group_key: group(),
            }]
        )
    );
}

#[test]
fn trust_answers_its_form_before_the_books() {
    // Arrange
    let mut clerk = clerk();
    clerk.trust(7, &[]);
    let keys = [holder(7).keys, holder(7).keys].concat();

    // Act
    let output = clerk.trust(7, &keys);

    // Assert
    assert_eq!(
        output,
        Output::CommandRejected(Rejection::RepeatedScheme { scheme: 1 })
    );
}

#[test]
fn trust_trusts_an_authority_once() {
    // Arrange
    let mut clerk = clerk();

    // Act
    let outputs = [clerk.trust(7, &holder(7).keys), clerk.trust(7, &[])];

    // Assert
    assert_eq!(
        outputs,
        [
            Output::AuthorityTrusted,
            Output::CommandRejected(Rejection::AuthorityAlreadyTrusted)
        ]
    );
    let Output::BooksShown { checkpoint } = clerk.show_books() else {
        panic!("the books shown");
    };
    assert_eq!(checkpoint.authorities, [holder(7)]);
}

#[test]
fn verify_answers_its_form_before_the_books() {
    // Arrange
    let mut clerk = founded();

    // Act
    let outputs = [
        clerk.verify(9, &claim(), Rule::AnyMember, &evidence(vec![])),
        clerk.verify(9, &claim(), Rule::AnyMember, &evidence(vec![forged(2)])),
    ];

    // Assert
    assert_eq!(
        outputs,
        [
            Output::CommandRejected(Rejection::NoSignatures),
            Output::CommandRejected(Rejection::EpochNotHeld)
        ]
    );
}

#[test]
fn verify_authority_answers_its_form_first() {
    // Arrange
    let mut clerk = clerk();
    let _ = clerk.trust(7, &holder(7).keys);
    let signature = genuine(7, &Statement::claim(&claim()));

    // Act
    let output = clerk.verify_authority(
        &claim(),
        Rule::AnyMember,
        &evidence(vec![signature.clone(), signature]),
    );

    // Assert
    assert_eq!(
        output,
        Output::CommandRejected(Rejection::RepeatedSigner { signer: 7 })
    );
}

#[test]
fn verify_authority_of_a_member_s_signature_fails_as_an_unknown_signer() {
    // Arrange
    let clerk = founded();

    // Act
    let output = clerk.verify_authority(
        &claim(),
        Rule::AnyMember,
        &evidence(vec![genuine(2, &Statement::claim(&claim()))]),
    );

    // Assert
    assert_eq!(
        output,
        Output::EvidenceFailed(Failure::UnknownSigner { signer: 2 })
    );
}

#[test]
fn verify_authority_of_a_threshold_signature_fails_as_holding_no_group_key() {
    // Arrange
    let mut clerk = grouped();
    let _ = clerk.trust(7, &holder(7).keys);

    // Act
    let output = clerk.verify_authority(
        &claim(),
        Rule::AnyMember,
        &Evidence::Threshold {
            signature: ToySignature::of(&group().bytes, &Statement::claim(&claim())),
        },
    );

    // Assert
    assert_eq!(output, Output::EvidenceFailed(Failure::NoGroupKey));
}

#[test]
fn verify_authority_of_an_authority_s_signature_answers_it_behind_the_claim() {
    // Arrange
    let mut clerk = clerk();
    let _ = clerk.trust(7, &holder(7).keys);

    // Act
    let output = clerk.verify_authority(
        &claim(),
        Rule::AnyMember,
        &evidence(vec![genuine(7, &Statement::claim(&claim()))]),
    );

    // Assert
    assert_eq!(output, Output::ClaimHeld { signers: vec![7] });
}

// An authority's claim is no epoch's, so books keeping claims keep none of it (§13).
#[test]
fn verify_authority_under_a_retention_holds_the_claim_and_keeps_nothing() {
    // Arrange
    let mut clerk = keeping(4, &Rc::new(Cell::new(0)));
    let _ = clerk.trust(7, &holder(7).keys);

    // Act
    let output = clerk.verify_authority(
        &claim(),
        Rule::AnyMember,
        &evidence(vec![genuine(7, &Statement::claim(&claim()))]),
    );

    // Assert
    let Output::BooksShown { checkpoint } = clerk.show_books() else {
        panic!("the books shown");
    };
    assert_eq!(
        (output, checkpoint.verified),
        (
            Output::ClaimHeld { signers: vec![7] },
            Some(VerifiedBook {
                retention: 4,
                claims: vec![]
            })
        )
    );
}

#[test]
fn verify_of_a_claim_short_of_its_rule_fails_naming_the_count() {
    // Arrange
    let mut clerk = founded();
    let statement = Statement::claim(&claim());

    // Act
    let output = clerk.verify(
        1,
        &claim(),
        Rule::AtLeast { signers: 2 },
        &evidence(vec![genuine(3, &statement)]),
    );

    // Assert
    assert_eq!(
        output,
        Output::EvidenceFailed(Failure::RuleNotMet { signers: 1 })
    );
}

#[test]
fn verify_of_a_genuine_claim_answers_the_signers_behind_it() {
    // Arrange
    let mut clerk = founded();
    let statement = Statement::claim(&claim());
    let signatures = vec![genuine(3, &statement), genuine(2, &statement)];

    // Act
    let output = clerk.verify(1, &claim(), Rule::AnyMember, &evidence(signatures));

    // Assert
    assert_eq!(
        output,
        Output::ClaimHeld {
            signers: vec![2, 3]
        }
    );
}

#[test]
fn verify_of_evidence_that_fails_answers_the_failure() {
    // Arrange
    let mut clerk = founded();

    // Act
    let output = clerk.verify(1, &claim(), Rule::AnyMember, &evidence(vec![forged(3)]));

    // Assert
    assert_eq!(
        output,
        Output::EvidenceFailed(Failure::SignatureInvalid { signer: 3 })
    );
}

#[test]
fn verify_under_a_retention_keeps_the_claim_once_and_verifies_its_evidence_once() {
    // Arrange
    let asked = Rc::new(Cell::new(0));
    let mut clerk = keeping(4, &asked);
    let statement = Statement::claim(&claim());
    let signatures = evidence(vec![genuine(3, &statement), genuine(2, &statement)]);

    // Act
    let outputs = [
        clerk.verify(1, &claim(), Rule::AnyMember, &signatures),
        clerk.verify(1, &claim(), Rule::AnyMember, &signatures),
    ];

    // Assert
    assert_eq!(
        outputs,
        [
            Output::ClaimHeld {
                signers: vec![2, 3]
            },
            Output::ClaimHeld {
                signers: vec![2, 3]
            }
        ]
    );
    assert_eq!(asked.get(), 2);
    let Output::BooksShown { checkpoint } = clerk.show_books() else {
        panic!("the books shown");
    };
    assert_eq!(
        checkpoint.verified,
        Some(VerifiedBook {
            retention: 4,
            claims: vec![VerifiedClaim {
                epoch: 1,
                claim: claim(),
                signers: vec![2, 3],
            }],
        })
    );
}
