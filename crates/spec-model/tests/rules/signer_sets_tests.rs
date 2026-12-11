// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::call::Call;
use padrino_spec_model::records::certification::Certification;
use padrino_spec_model::records::epoch_record::EpochRecord;
use padrino_spec_model::records::group_key::GroupKey;
use padrino_spec_model::records::instance_state::InstanceState;
use padrino_spec_model::records::member::Member;
use padrino_spec_model::rules::signer_sets::SignerSets;
use serde_json::Value;
use serde_json::json;

fn books() -> InstanceState {
    InstanceState {
        node: 1,
        incarnation: 1,
        authorities: vec![member(7)],
        epochs: vec![EpochRecord {
            epoch: 1,
            members: vec![member(2)],
            group_key: Some(group()),
            certification: Certification::Founded,
        }],
        admissions: vec![],
        admissions_bound: None,
        ascending_epochs: false,
        epochs_bound: None,
        revoked: vec![],
        retention: None,
        verified: Vec::new(),
        transcripts: Vec::new(),
        next_receipt: 1,
    }
}

fn group() -> GroupKey {
    GroupKey {
        scheme: 1,
        bytes: vec![0x9a],
        threshold: 2,
    }
}

fn member(id: u64) -> Member {
    Member { id, keys: vec![] }
}

fn warranted(name: &str, epoch: &str, root: &str) -> Value {
    json!({name: {"epoch": epoch, "members": [], "newcomer": "9", "keys": [],
                  "warrant": {"root": {root: {}}, "rule": {"AnyMember": {}}, "evidence": {"Threshold": {"signature": ""}}}}})
}

#[test]
fn of_a_chain_certification_is_the_epoch_before_with_its_group_key() {
    // Arrange
    let command = warranted("CertifyEpoch", "2", "Chain");

    // Act
    let set = SignerSets::of(&Call::from_value(&command), &books());

    // Assert
    assert_eq!(set, (vec![member(2)], true, Some(group())));
}

#[test]
fn of_a_claim_or_shares_is_the_epoch_named() {
    // Arrange
    let claim = json!({"VerifyClaim": {"epoch": "1", "claim": {"kind": "7", "digest": ""}, "rule": {"AnyMember": {}}, "evidence": {"Threshold": {"signature": ""}}}});
    let shares = json!({"CombineShares": {"epoch": "1", "claim": {"kind": "7", "digest": ""}, "shares": []}});

    // Act
    let sets =
        [&claim, &shares].map(|command| SignerSets::of(&Call::from_value(command), &books()));

    // Assert
    assert_eq!(
        sets,
        [
            (vec![member(2)], true, Some(group())),
            (vec![member(2)], true, Some(group()))
        ]
    );
}

#[test]
fn of_an_authority_s_warrant_is_the_authorities_with_no_group_key() {
    // Arrange
    let command = warranted("PresentCredential", "1", "Authority");

    // Act
    let set = SignerSets::of(&Call::from_value(&command), &books());

    // Assert
    assert_eq!(set, (vec![member(7)], false, None));
}
