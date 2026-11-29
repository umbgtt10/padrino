// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::call::Call;
use padrino_spec_model::records::key::Key;
use padrino_spec_model::records::member::Member;
use padrino_spec_model::records::signature::Signature;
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
fn signatures_of_a_command_are_its_evidence_s_wherever_it_is() {
    // Arrange
    let warranted = certification();
    let claimed = verification();

    // Act
    let signatures = [
        Call::from_value(&warranted).signatures(),
        Call::from_value(&claimed).signatures(),
    ];

    // Assert
    assert_eq!(
        signatures,
        [
            vec![Signature {
                signer: 1,
                scheme: 1,
                bytes: vec![0x01, 0x02],
            }],
            vec![Signature {
                signer: 3,
                scheme: 2,
                bytes: vec![0xff],
            }],
        ]
    );
}
