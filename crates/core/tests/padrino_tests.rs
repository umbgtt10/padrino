// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::recording_observer::Calls;
use crate::support::recording_observer::RecordingObserver;
use crate::support::toy_signature::ToySignature;
use crate::support::toy_singles::ToySingles;
use padrino::command::Command;
use padrino::failure::Failure;
use padrino::fresh::Fresh;
use padrino::instance_id::InstanceId;
use padrino::key::Key;
use padrino::member::Member;
use padrino::no_op_observer::NoOpObserver;
use padrino::origin::Origin;
use padrino::output::Output;
use padrino::padrino::Padrino;
use padrino::receipt::Receipt;
use padrino::registry::certification::Certification;
use padrino::registry::checkpoint::Checkpoint;
use padrino::registry::epoch_record::EpochRecord;
use padrino::rejection::Rejection;
use padrino::traits::observer::Observer;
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
use std::cell::RefCell;
use std::rc::Rc;

const INSTANCE: InstanceId = InstanceId {
    node: 2,
    incarnation: 3,
};

fn capabilities() -> Capabilities {
    Capabilities {
        singles: vec![Box::new(ToySingles::new(1, Rc::new(Cell::new(0))))],
        batches: vec![],
        aggregates: vec![],
        thresholds: vec![],
        generations: vec![],
        decryptions: vec![],
    }
}

fn evidence(signer: u64, statement: &[u8]) -> Evidence {
    Evidence::Individual {
        signatures: vec![Signature {
            signer,
            scheme: 1,
            bytes: ToySignature::of(&key_bytes(signer), statement),
        }],
    }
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

fn instance(observer: Box<dyn Observer>) -> Padrino {
    Padrino::new(
        Origin::Fresh(Fresh {
            instance: INSTANCE,
            retention: None,
            admissions_bound: None,
            ascending_epochs: false,
            epochs_bound: None,
        }),
        capabilities(),
        observer,
    )
}

fn key_bytes(id: u64) -> Vec<u8> {
    vec![u8::try_from(id * 0x11).expect("a small id")]
}

fn warrant(root: Root, evidence: Evidence) -> Warrant {
    Warrant {
        root,
        rule: Rule::AnyMember,
        evidence,
    }
}

#[test]
fn new_of_a_fresh_origin_answers_books_holding_nothing() {
    // Arrange
    let mut padrino = instance(Box::new(NoOpObserver));

    // Act
    let receipt = padrino.process(Command::ShowBooks);

    // Assert
    assert_eq!(
        receipt,
        Receipt {
            number: 1,
            output: Output::BooksShown {
                checkpoint: Checkpoint {
                    instance: INSTANCE,
                    authorities: vec![],
                    epochs: vec![],
                    admissions: vec![],
                    admissions_bound: None,
                    ascending_epochs: false,
                    epochs_bound: None,
                    revoked: vec![],
                    verified: None,
                    transcripts: vec![],
                    next_receipt: 2,
                }
            }
        }
    );
}

#[test]
fn new_of_a_fresh_origin_with_an_admissions_bound_keeps_the_admissions_under_it() {
    // Arrange
    let mut padrino = Padrino::new(
        Origin::Fresh(Fresh {
            instance: INSTANCE,
            retention: None,
            admissions_bound: Some(1),
            ascending_epochs: false,
            epochs_bound: None,
        }),
        capabilities(),
        Box::new(NoOpObserver),
    );
    let _ = padrino.process(Command::FoundEpoch {
        epoch: 1,
        members: vec![holder(2)],
        group_key: None,
    });
    for newcomer in [4, 5] {
        let credential = Statement::credential(1, newcomer, &[]);
        let _ = padrino.process(Command::PresentCredential {
            newcomer,
            keys: vec![],
            epoch: 1,
            warrant: warrant(Root::Chain, evidence(2, &credential)),
        });
    }

    // Act
    let output = padrino.process(Command::ShowBooks).output;

    // Assert
    let Output::BooksShown { checkpoint } = output else {
        panic!("the books shown, not {output:?}");
    };
    let newcomers: Vec<u64> = checkpoint
        .admissions
        .iter()
        .map(|admission| admission.newcomer)
        .collect();
    assert_eq!((newcomers, checkpoint.admissions_bound), (vec![5], Some(1)));
}

#[test]
fn new_of_a_fresh_origin_with_ascending_epochs_and_an_epochs_bound_holds_its_epochs_so() {
    // Arrange
    let mut padrino = Padrino::new(
        Origin::Fresh(Fresh {
            instance: INSTANCE,
            retention: None,
            admissions_bound: None,
            ascending_epochs: true,
            epochs_bound: Some(1),
        }),
        capabilities(),
        Box::new(NoOpObserver),
    );
    let _ = padrino.process(Command::FoundEpoch {
        epoch: 10,
        members: vec![holder(2)],
        group_key: None,
    });
    let certified = Statement::epoch_set(20, &[holder(3)], None);
    let _ = padrino.process(Command::CertifyEpoch {
        epoch: 20,
        members: vec![holder(3)],
        group_key: None,
        warrant: warrant(Root::Chain, evidence(2, &certified)),
    });

    // Act
    let output = padrino.process(Command::ShowBooks).output;

    // Assert
    let Output::BooksShown { checkpoint } = output else {
        panic!("the books shown, not {output:?}");
    };
    let held: Vec<u64> = checkpoint
        .epochs
        .iter()
        .map(|record| record.epoch)
        .collect();
    assert_eq!(
        (held, checkpoint.ascending_epochs, checkpoint.epochs_bound),
        (vec![20], true, Some(1))
    );
}

#[test]
fn process_numbers_each_receipt_one_more_than_the_last_whatever_its_output() {
    // Arrange
    let mut padrino = instance(Box::new(NoOpObserver));

    // Act
    let numbers = [
        padrino.process(Command::ShowEpoch { epoch: 9 }),
        padrino.process(Command::RevokeMember { member: 3 }),
        padrino.process(Command::RevokeMember { member: 3 }),
    ]
    .map(|receipt| receipt.number);

    // Assert
    assert_eq!(numbers, [1, 2, 3]);
}

#[test]
fn process_sends_an_authority_s_claim_to_the_authorities() {
    // Arrange
    let mut padrino = instance(Box::new(NoOpObserver));
    let claim = Claim {
        kind: 7,
        digest: vec![0xab],
        slot: None,
    };
    let _ = padrino.process(Command::TrustAuthority {
        authority: 7,
        keys: holder(7).keys,
    });

    // Act
    let output = padrino
        .process(Command::VerifyAuthorityClaim {
            claim: claim.clone(),
            rule: Rule::AnyMember,
            evidence: evidence(7, &Statement::claim(&claim)),
        })
        .output;

    // Assert
    assert_eq!(output, Output::ClaimHeld { signers: vec![7] });
}

#[test]
fn process_sends_each_command_to_what_it_says() {
    // Arrange
    let mut padrino = instance(Box::new(NoOpObserver));
    let claim = Claim {
        kind: 7,
        digest: vec![0xab],
        slot: None,
    };
    let certified = Statement::epoch_set(2, &[holder(3)], None);
    let credential = Statement::credential(2, 4, &[]);
    let commands = vec![
        Command::TrustAuthority {
            authority: 7,
            keys: holder(7).keys,
        },
        Command::FoundEpoch {
            epoch: 1,
            members: vec![holder(2)],
            group_key: None,
        },
        Command::CertifyEpoch {
            epoch: 2,
            members: vec![holder(3)],
            group_key: None,
            warrant: warrant(Root::Authority, evidence(7, &certified)),
        },
        Command::PresentCredential {
            newcomer: 4,
            keys: vec![],
            epoch: 2,
            warrant: warrant(Root::Chain, evidence(3, &credential)),
        },
        Command::VerifyClaim {
            epoch: 2,
            claim: claim.clone(),
            rule: Rule::AnyMember,
            evidence: evidence(3, &Statement::claim(&claim)),
        },
        Command::RevokeMember { member: 3 },
        Command::ShowEpoch { epoch: 1 },
        Command::ShowEquivocations { kind: 7, slot: 0 },
        Command::CombineShares {
            epoch: 1,
            claim: claim.clone(),
            shares: vec![Share {
                signer: 2,
                bytes: vec![],
            }],
        },
        Command::RecordTranscript {
            epoch: 3,
            scheme: 1,
            transcript: vec![],
        },
        Command::CheckDecryptionShares {
            epoch: 1,
            ciphertext: vec![0xc1],
            shares: vec![],
        },
    ];

    // Act
    let outputs: Vec<Output> = commands
        .into_iter()
        .map(|command| padrino.process(command).output)
        .collect();

    // Assert
    assert_eq!(
        outputs,
        [
            Output::AuthorityTrusted,
            Output::EpochFounded,
            Output::EpochCertified,
            Output::NewcomerAdmitted,
            Output::ClaimHeld { signers: vec![3] },
            Output::MemberRevoked,
            Output::EpochShown {
                record: EpochRecord {
                    epoch: 1,
                    members: vec![holder(2)],
                    group_key: None,
                    certification: Certification::Founded,
                }
            },
            Output::EquivocationsShown {
                equivocations: vec![]
            },
            Output::EvidenceFailed(Failure::NoGroupKey),
            Output::EvidenceFailed(Failure::SchemeNotInjected { scheme: 1 }),
            Output::CommandRejected(Rejection::NoSignatures),
        ]
    );
}

#[test]
fn process_tells_the_observer_each_call_once_with_its_receipt() {
    // Arrange
    let calls: Calls = Rc::new(RefCell::new(Vec::new()));
    let mut padrino = instance(Box::new(RecordingObserver::new(Rc::clone(&calls))));

    // Act
    let receipts = [
        padrino.process(Command::RevokeMember { member: 3 }),
        padrino.process(Command::RevokeMember { member: 3 }),
    ];

    // Assert
    assert_eq!(
        receipts.map(|receipt| receipt.output),
        [
            Output::MemberRevoked,
            Output::CommandRejected(Rejection::AlreadyRevoked)
        ]
    );
    assert_eq!(
        *calls.borrow(),
        [
            (
                Command::RevokeMember { member: 3 },
                Receipt {
                    number: 1,
                    output: Output::MemberRevoked
                }
            ),
            (
                Command::RevokeMember { member: 3 },
                Receipt {
                    number: 2,
                    output: Output::CommandRejected(Rejection::AlreadyRevoked)
                }
            ),
        ]
    );
}
