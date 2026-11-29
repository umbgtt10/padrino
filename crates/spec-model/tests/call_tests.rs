// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::call::Call;
use padrino_spec_model::origin::Origin;
use padrino_spec_model::records::group_key::GroupKey;
use padrino_spec_model::records::key::Key;
use padrino_spec_model::records::member::Member;
use padrino_spec_model::records::shape::Shape;
use padrino_spec_model::records::signature::Signature;
use padrino_spec_model::statement::Statement;
use padrino_spec_model::subject::Subject;
use serde_json::Value;
use serde_json::json;

fn certification() -> Value {
    json!({"CertifyEpoch": {
        "epoch": "2",
        "members": [{"member": "4", "keys": [{"scheme": "1", "bytes": "aa"}]}],
        "warrant": {
            "root": {"Chain": {}},
            "rule": {"AtLeast": {"signers": "2"}},
            "evidence": {"Individual": {"signatures": [
                {"signer": "1", "scheme": "1", "bytes": "0102"}
            ]}}
        }
    }})
}

fn verification() -> Value {
    json!({"VerifyClaim": {
        "epoch": "1",
        "claim": {"kind": "7", "digest": "abcd"},
        "rule": {"AnyMember": {}},
        "evidence": {"Individual": {"signatures": [
            {"signer": "3", "scheme": "2", "bytes": "ff"}
        ]}}
    }})
}

#[test]
fn claim_of_a_claim_in_a_slot_carries_the_slot() {
    // Arrange
    let mut command = verification();
    command["VerifyClaim"]["claim"]["slot"] = json!("9");

    // Act
    let claim = Call::from_value(&command).claim();

    // Assert
    assert_eq!(claim, (7, vec![0xab, 0xcd], Some(9)));
}

#[test]
fn claim_of_a_verification_is_its_kind_and_digest_and_no_slot() {
    // Arrange
    let command = verification();

    // Act
    let claim = Call::from_value(&command).claim();

    // Assert
    assert_eq!(claim, (7, vec![0xab, 0xcd], None));
}

#[test]
fn field_of_a_name_is_what_the_command_carries_under_it_unread() {
    // Arrange
    let command =
        json!({"CheckDecryptionShares": {"epoch": "1", "ciphertext": "c1c2", "shares": []}});

    // Act
    let field = Call::from_value(&command).field("ciphertext");

    // Assert
    assert_eq!(field, &json!("c1c2"));
}

#[test]
fn group_key_of_a_founding_with_one_is_it_and_of_another_none() {
    // Arrange
    let with = json!({"FoundEpoch": {"epoch": "1", "members": [], "group_key": {"scheme": "1", "bytes": "9a", "threshold": "2"}}});
    let without = json!({"FoundEpoch": {"epoch": "1", "members": []}});

    // Act
    let keys = [&with, &without].map(|command| Call::from_value(command).group_key());

    // Assert
    assert_eq!(
        keys,
        [
            Some(GroupKey {
                scheme: 1,
                bytes: vec![0x9a],
                threshold: 2
            }),
            None
        ]
    );
}

#[test]
fn holders_of_a_certification_are_its_members() {
    // Arrange
    let command = certification();

    // Act
    let holders = Call::from_value(&command).holders();

    // Assert
    assert_eq!(
        holders,
        vec![Member {
            id: 4,
            keys: vec![Key {
                scheme: 1,
                bytes: vec![0xaa],
            }],
        }]
    );
}

#[test]
fn holders_of_a_credential_are_the_newcomer_and_its_keys() {
    // Arrange
    let command = json!({"PresentCredential": {
        "newcomer": "9", "epoch": "1",
        "keys": [{"scheme": "2", "bytes": "01"}],
        "warrant": {"root": {"Authority": {}}, "rule": {"AnyMember": {}},
                    "evidence": {"Individual": {"signatures": []}}}
    }});

    // Act
    let holders = Call::from_value(&command).holders();

    // Assert
    assert_eq!(
        holders,
        vec![Member {
            id: 9,
            keys: vec![Key {
                scheme: 2,
                bytes: vec![0x01],
            }],
        }]
    );
}

#[test]
fn holders_of_an_authority_trusted_are_the_authority_and_its_keys() {
    // Arrange
    let command = json!({"TrustAuthority": {"authority": "5", "keys": []}});

    // Act
    let holders = Call::from_value(&command).holders();

    // Assert
    assert_eq!(
        holders,
        vec![Member {
            id: 5,
            keys: vec![]
        }]
    );
}

#[test]
fn name_of_a_command_is_its_variant_s() {
    // Arrange
    let command = json!({"ShowBooks": {}});

    // Act
    let call = Call::from_value(&command);

    // Assert
    assert_eq!(call.name(), "ShowBooks");
}

#[test]
fn named_signers_of_each_shape_are_the_signers_it_names() {
    // Arrange
    let aggregate = json!({"VerifyClaim": {"epoch": "1", "claim": {"kind": "7", "digest": ""}, "rule": {"AnyMember": {}},
                                           "evidence": {"Aggregate": {"scheme": "1", "signers": ["3", "2"], "signature": ""}}}});
    let threshold = json!({"VerifyClaim": {"epoch": "1", "claim": {"kind": "7", "digest": ""}, "rule": {"AnyMember": {}},
                                           "evidence": {"Threshold": {"signature": "9a"}}}});
    let shares = json!({"CombineShares": {"epoch": "1", "claim": {"kind": "7", "digest": ""}, "shares": [{"signer": "4", "bytes": ""}]}});
    let individual = verification();

    // Act
    let named = [&aggregate, &threshold, &shares, &individual]
        .map(|command| Call::from_value(command).named_signers());

    // Assert
    assert_eq!(named, [vec![3, 2], vec![], vec![4], vec![3]]);
}

#[test]
fn number_of_a_field_is_its_u64() {
    // Arrange
    let command = json!({"RevokeMember": {"member": "12"}});

    // Act
    let member = Call::from_value(&command).number("member");

    // Assert
    assert_eq!(member, 12);
}

#[test]
fn root_of_a_command_is_its_warrant_s_or_none() {
    // Arrange
    let warranted = certification();
    let claimed = verification();

    // Act
    let roots = [
        Call::from_value(&warranted).root(),
        Call::from_value(&claimed).root(),
    ];

    // Assert
    assert_eq!(roots, [Some("Chain"), None]);
}

#[test]
fn rule_of_a_command_is_its_warrant_s_or_its_own() {
    // Arrange
    let warranted = certification();
    let claimed = verification();

    // Act
    let rules = [
        Call::from_value(&warranted).rule(),
        Call::from_value(&claimed).rule(),
    ];

    // Assert
    assert_eq!(
        rules,
        [
            &json!({"AtLeast": {"signers": "2"}}),
            &json!({"AnyMember": {}})
        ]
    );
}

#[test]
fn shape_of_decryption_shares_is_their_shares_and_their_statement_the_ciphertext() {
    // Arrange
    let command = json!({"CheckDecryptionShares": {"epoch": "1", "ciphertext": "c1c2", "shares": [{"signer": "4", "bytes": "cd"}]}});
    let empty = Origin::state(&json!({"Fresh": {"instance": {"node": "1", "incarnation": "1"}}}));

    // Act
    let call = Call::from_value(&command);

    // Assert
    assert_eq!(call.shape(), Shape::Shares(vec![(4, vec![0xcd])]));
    assert_eq!(call.statement(&empty), [0xc1, 0xc2]);
}

#[test]
fn shape_of_each_evidence_is_what_it_carries() {
    // Arrange
    let aggregate = json!({"VerifyClaim": {"epoch": "1", "claim": {"kind": "7", "digest": ""}, "rule": {"AnyMember": {}},
                                           "evidence": {"Aggregate": {"scheme": "1", "signers": ["3"], "signature": "ab"}}}});
    let threshold = json!({"VerifyClaim": {"epoch": "1", "claim": {"kind": "7", "digest": ""}, "rule": {"AnyMember": {}},
                                           "evidence": {"Threshold": {"signature": "9a"}}}});
    let shares = json!({"CombineShares": {"epoch": "1", "claim": {"kind": "7", "digest": ""}, "shares": [{"signer": "4", "bytes": "cd"}]}});

    // Act
    let shapes = [&aggregate, &threshold, &shares].map(|command| Call::from_value(command).shape());

    // Assert
    assert_eq!(
        shapes,
        [
            Shape::Aggregate {
                scheme: 1,
                signers: vec![3],
                signature: vec![0xab]
            },
            Shape::Threshold(vec![0x9a]),
            Shape::Shares(vec![(4, vec![0xcd])]),
        ]
    );
}

#[test]
fn shape_of_individual_evidence_is_its_signatures_wherever_it_is() {
    // Arrange
    let warranted = certification();
    let claimed = verification();

    // Act
    let shapes = [
        Call::from_value(&warranted).shape(),
        Call::from_value(&claimed).shape(),
    ];

    // Assert
    assert_eq!(
        shapes,
        [
            Shape::Individual(vec![Signature {
                signer: 1,
                scheme: 1,
                bytes: vec![0x01, 0x02],
            }]),
            Shape::Individual(vec![Signature {
                signer: 3,
                scheme: 2,
                bytes: vec![0xff],
            }]),
        ]
    );
}

#[test]
fn statement_of_a_certification_bringing_no_group_key_writes_the_transcript_s() {
    // Arrange
    let pending = GroupKey {
        scheme: 1,
        bytes: vec![0x9b],
        threshold: 2,
    };
    let mut books =
        Origin::state(&json!({"Fresh": {"instance": {"node": "1", "incarnation": "1"}}}));
    books.transcripts = vec![(2, pending.clone())];
    let certification = json!({"CertifyEpoch": {"epoch": "2", "members": [],
        "warrant": {"root": {"Chain": {}}, "rule": {"AnyMember": {}}, "evidence": {"Threshold": {"signature": ""}}}}});

    // Act
    let statement = Call::from_value(&certification).statement(&books);

    // Assert
    assert_eq!(
        statement,
        Statement::of(&Subject::EpochSet {
            epoch: 2,
            members: &[],
            group_key: Some(&pending)
        })
    );
}

#[test]
fn statement_of_each_command_is_its_subject_s() {
    // Arrange
    let certification = json!({"CertifyEpoch": {"epoch": "2", "members": [], "group_key": {"scheme": "1", "bytes": "9a", "threshold": "2"},
                                                "warrant": {"root": {"Chain": {}}, "rule": {"AnyMember": {}}, "evidence": {"Threshold": {"signature": ""}}}}});
    let shares = json!({"CombineShares": {"epoch": "1", "claim": {"kind": "7", "digest": "ab"}, "shares": []}});
    let group = GroupKey {
        scheme: 1,
        bytes: vec![0x9a],
        threshold: 2,
    };

    // Act
    let empty = Origin::state(&json!({"Fresh": {"instance": {"node": "1", "incarnation": "1"}}}));
    let statements =
        [&certification, &shares].map(|command| Call::from_value(command).statement(&empty));

    // Assert
    assert_eq!(
        statements,
        [
            Statement::of(&Subject::EpochSet {
                epoch: 2,
                members: &[],
                group_key: Some(&group)
            }),
            Statement::of(&Subject::Claim {
                kind: 7,
                digest: &[0xab],
                slot: None
            }),
        ]
    );
}
