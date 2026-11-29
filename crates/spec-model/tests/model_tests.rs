// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::spec_files::SpecFiles;
use padrino_spec_model::encoding::Encoding;
use padrino_spec_model::model::Model;
use padrino_spec_model::origin::Origin;
use padrino_spec_model::statement::Statement;
use padrino_spec_model::subject::Subject;
use padrino_spec_model::table::decision_table::DecisionTable;
use serde_json::Value;
use serde_json::json;

fn founding(scheme: &str) -> Value {
    json!({"FoundEpoch": {
        "epoch": "1", "members": [{"member": "2", "keys": [{"scheme": scheme, "bytes": "22"}]}],
    }})
}

fn fresh(injected: &[u64]) -> Model {
    Model::new(
        DecisionTable::from_value(&SpecFiles::matrix()),
        Origin::state(&json!({"Fresh": {"instance": {"node": "2", "incarnation": "3"}}})),
        injected.to_vec(),
    )
}

fn signed_claim(scheme: &str) -> Value {
    let statement = Statement::of(&Subject::Claim {
        kind: 7,
        digest: &[0xab, 0xcd],
        slot: None,
    });
    let bytes = Encoding::bytes(&[&[0x22], statement.as_slice()].concat());
    json!({"VerifyClaim": {
        "epoch": "1", "claim": {"kind": "7", "digest": "abcd"}, "rule": {"AnyMember": {}},
        "evidence": {"Individual": {"signatures": [{"signer": "2", "scheme": scheme, "bytes": bytes}]}},
    }})
}

#[test]
fn process_of_a_change_s_row_changes_the_books_the_next_command_meets() {
    // Arrange
    let mut model = fresh(&[1, 2]);
    let trust = json!({"TrustAuthority": {"authority": "7", "keys": []}});
    model.process(&trust);

    // Act
    let answer = model.process(&trust);

    // Assert
    assert_eq!(answer.row, "authority-already-trusted");
    assert_eq!(
        answer.receipt,
        json!({"number": "2", "output": {"CommandRejected": {"AuthorityAlreadyTrusted": {}}}})
    );
}

#[test]
fn process_of_a_command_answers_the_first_row_that_applies() {
    // Arrange
    let mut model = fresh(&[1, 2]);

    // Act
    let answer = model.process(&json!({"FoundEpoch": {"epoch": "1", "members": []}}));

    // Assert
    assert_eq!(answer.row, "no-members");
    assert_eq!(
        answer.receipt,
        json!({"number": "1", "output": {"CommandRejected": {"NoMembers": {}}}})
    );
}

#[test]
fn process_of_a_credential_whose_evidence_fails_records_it_refused() {
    // Arrange
    let mut model = fresh(&[1, 2]);
    model.process(&founding("1"));
    let credential = json!({"PresentCredential": {
        "newcomer": "4", "keys": [], "epoch": "1",
        "warrant": {"root": {"Chain": {}}, "rule": {"AnyMember": {}},
                    "evidence": {"Individual": {"signatures": [{"signer": "5", "scheme": "1", "bytes": ""}]}}},
    }});

    // Act
    let answer = model.process(&credential);

    // Assert
    assert_eq!(answer.row, "unknown-signer");
    assert_eq!(
        answer.receipt["output"],
        json!({"EvidenceFailed": {"UnknownSigner": {"signer": "5"}}})
    );
    assert_eq!(
        model.process(&json!({"ShowBooks": {}})).receipt["output"]["BooksShown"]["checkpoint"]["admissions"],
        json!([{
            "newcomer": "4", "epoch": "1", "keys": [],
            "backing": {"root": {"Chain": {}}, "rule": {"AnyMember": {}}, "signers": ["5"]},
            "answer": {"Refused": {"UnknownSigner": {"signer": "5"}}},
        }])
    );
}

#[test]
fn process_of_a_genuine_claim_answers_the_signers_behind_it() {
    // Arrange
    let mut model = fresh(&[1, 2]);
    model.process(&founding("1"));

    // Act
    let answer = model.process(&signed_claim("1"));

    // Assert
    assert_eq!(answer.row, "claim-held");
    assert_eq!(
        answer.receipt,
        json!({"number": "2", "output": {"ClaimHeld": {"signers": ["2"]}}})
    );
}

#[test]
fn process_of_each_command_numbers_its_receipt_one_more_than_the_last() {
    // Arrange
    let mut model = fresh(&[1, 2]);

    // Act
    let numbers = [
        model.process(&json!({"ShowEpoch": {"epoch": "9"}})),
        model.process(&json!({"ShowBooks": {}})),
    ]
    .map(|answer| answer.receipt["number"].clone());

    // Assert
    assert_eq!(numbers, [json!("1"), json!("2")]);
}

#[test]
fn process_of_evidence_in_a_scheme_fails_where_the_scheme_is_not_injected() {
    // Arrange
    let mut models = [fresh(&[1]), fresh(&[1, 2])];
    for model in &mut models {
        model.process(&founding("2"));
    }

    // Act
    let outputs =
        models.map(|mut model| model.process(&signed_claim("2")).receipt["output"].clone());

    // Assert
    assert_eq!(
        outputs,
        [
            json!({"EvidenceFailed": {"SchemeNotInjected": {"scheme": "2"}}}),
            json!({"ClaimHeld": {"signers": ["2"]}}),
        ]
    );
}

#[test]
fn process_of_show_books_answers_the_state_after_its_own_call() {
    // Arrange
    let mut model = fresh(&[1, 2]);

    // Act
    let answer = model.process(&json!({"ShowBooks": {}}));

    // Assert
    assert_eq!(answer.row, "books-shown");
    assert_eq!(
        answer.receipt,
        json!({"number": "1", "output": {"BooksShown": {"checkpoint": {
            "instance": {"node": "2", "incarnation": "3"},
            "authorities": [],
            "epochs": [],
            "admissions": [],
            "revoked": [],
            "next_receipt": "2",
        }}}})
    );
}
