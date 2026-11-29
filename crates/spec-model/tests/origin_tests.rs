// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::instance_state::InstanceState;
use padrino_spec_model::origin::Origin;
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
            next_receipt: 1,
        }
    );
}
