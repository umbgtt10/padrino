// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::call::Call;
use padrino_spec_model::rules::form_rows::FormRows;
use serde_json::Value;
use serde_json::json;

fn founding(members: Value) -> Value {
    json!({"FoundEpoch": {"epoch": "1", "members": members}})
}

fn verification(signers: &[&str]) -> Value {
    let signatures: Vec<Value> = signers
        .iter()
        .map(|signer| json!({"signer": signer, "scheme": "1", "bytes": ""}))
        .collect();
    json!({"VerifyClaim": {
        "epoch": "1", "claim": {"kind": "1", "digest": ""}, "rule": {"AnyMember": {}},
        "evidence": {"Individual": {"signatures": signatures}}
    }})
}

#[test]
fn answer_of_a_row_not_about_the_form_is_none() {
    // Arrange
    let command = founding(json!([]));

    // Act
    let answer = FormRows::answer("epoch-founded", &Call::from_value(&command));

    // Assert
    assert_eq!(answer, None);
}

#[test]
fn answer_of_no_members_to_a_command_with_members_is_none() {
    // Arrange
    let command = founding(json!([{"member": "1", "keys": []}]));

    // Act
    let applies = FormRows::answer("no-members", &Call::from_value(&command));

    // Assert
    assert_eq!(applies, None);
}

#[test]
fn answer_of_no_members_to_a_command_without_members_carries_nothing() {
    // Arrange
    let command = founding(json!([]));

    // Act
    let applies = FormRows::answer("no-members", &Call::from_value(&command));

    // Assert
    assert_eq!(applies, Some(json!({})));
}

#[test]
fn answer_of_no_signatures_to_an_aggregate_of_no_signers_and_never_to_a_threshold_signature() {
    // Arrange
    let shaped = |evidence: Value| json!({"VerifyClaim": {"epoch": "1", "claim": {"kind": "7", "digest": ""}, "rule": {"AnyMember": {}}, "evidence": evidence}});
    let commands = [
        shaped(json!({"Aggregate": {"scheme": "1", "signers": [], "signature": ""}})),
        shaped(json!({"Threshold": {"signature": ""}})),
        json!({"CombineShares": {"epoch": "1", "claim": {"kind": "7", "digest": ""}, "shares": []}}),
    ];

    // Act
    let answers =
        commands.map(|command| FormRows::answer("no-signatures", &Call::from_value(&command)));

    // Assert
    assert_eq!(answers, [Some(json!({})), None, Some(json!({}))]);
}

#[test]
fn answer_of_no_signatures_to_evidence_without_signatures_carries_nothing_and_with_one_is_none() {
    // Arrange
    let none = verification(&[]);
    let one = verification(&["2"]);

    // Act
    let applies = [
        FormRows::answer("no-signatures", &Call::from_value(&none)),
        FormRows::answer("no-signatures", &Call::from_value(&one)),
    ];

    // Assert
    assert_eq!(applies, [Some(json!({})), None]);
}

#[test]
fn answer_of_repeated_member_to_members_named_more_than_once_is_the_lowest() {
    // Arrange
    let repeated = founding(json!([
        {"member": "5", "keys": []}, {"member": "3", "keys": []},
        {"member": "5", "keys": []}, {"member": "3", "keys": []}
    ]));
    let distinct = founding(json!([{"member": "5", "keys": []}, {"member": "3", "keys": []}]));

    // Act
    let applies = [
        FormRows::answer("repeated-member", &Call::from_value(&repeated)),
        FormRows::answer("repeated-member", &Call::from_value(&distinct)),
    ];

    // Assert
    assert_eq!(applies, [Some(json!({"member": "3"})), None]);
}

#[test]
fn answer_of_repeated_scheme_is_the_lowest_scheme_one_holder_names_more_than_once() {
    // Arrange
    let repeated = founding(json!([
        {"member": "1", "keys": [{"scheme": "2", "bytes": "aa"}, {"scheme": "2", "bytes": "bb"}]},
        {"member": "2", "keys": [{"scheme": "1", "bytes": "aa"}, {"scheme": "1", "bytes": "bb"}]}
    ]));
    let across_holders = founding(json!([
        {"member": "1", "keys": [{"scheme": "1", "bytes": "aa"}]},
        {"member": "2", "keys": [{"scheme": "1", "bytes": "bb"}]}
    ]));

    // Act
    let applies = [
        FormRows::answer("repeated-scheme", &Call::from_value(&repeated)),
        FormRows::answer("repeated-scheme", &Call::from_value(&across_holders)),
    ];

    // Assert
    assert_eq!(applies, [Some(json!({"scheme": "1"})), None]);
}

#[test]
fn answer_of_repeated_signer_to_an_aggregate_naming_a_signer_twice() {
    // Arrange
    let command = json!({"VerifyClaim": {"epoch": "1", "claim": {"kind": "7", "digest": ""}, "rule": {"AnyMember": {}},
                                         "evidence": {"Aggregate": {"scheme": "1", "signers": ["3", "3"], "signature": ""}}}});

    // Act
    let answer = FormRows::answer("repeated-signer", &Call::from_value(&command));

    // Assert
    assert_eq!(answer, Some(json!({"signer": "3"})));
}

#[test]
fn answer_of_repeated_signer_to_evidence_naming_a_signer_more_than_once_is_the_lowest() {
    // Arrange
    let repeated = verification(&["4", "2", "4", "2"]);
    let distinct = verification(&["4", "2"]);

    // Act
    let applies = [
        FormRows::answer("repeated-signer", &Call::from_value(&repeated)),
        FormRows::answer("repeated-signer", &Call::from_value(&distinct)),
    ];

    // Assert
    assert_eq!(applies, [Some(json!({"signer": "2"})), None]);
}
