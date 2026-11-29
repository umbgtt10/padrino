// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::origin::Origin;
use padrino_spec_model::records::instance_state::InstanceState;
use serde_json::json;

#[test]
fn state_of_a_fresh_origin_holds_nothing_and_its_first_receipt_is_1() {
    // Arrange
    let origin = json!({"Fresh": {"instance": {"node": "2", "incarnation": "3"}}});

    // Act
    let state = Origin::state(&origin);

    // Assert
    assert_eq!(
        state,
        InstanceState {
            node: 2,
            incarnation: 3,
            authorities: vec![],
            epochs: vec![],
            admissions: vec![],
            revoked: vec![],
            retention: None,
            verified: Vec::new(),
            transcripts: Vec::new(),
            next_receipt: 1,
        }
    );
}

#[test]
fn state_of_a_fresh_origin_with_a_retention_keeps_it_and_no_claim_yet() {
    // Arrange
    let origin =
        json!({"Fresh": {"instance": {"node": "2", "incarnation": "3"}, "retention": "4"}});

    // Act
    let state = Origin::state(&origin);

    // Assert
    assert_eq!((state.retention, state.verified), (Some(4), vec![]));
}
