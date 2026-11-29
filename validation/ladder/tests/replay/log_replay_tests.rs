// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The replay tier: logs of random sequences, written from what an instance's
// observer was told, in the specification's step form, and replayed into a
// fresh instance of the same origin -- every receipt rebuilt -- and a log with
// a line lost, the gap found where it is.

use crate::support::log_replay::LogReplay;
use crate::support::matrix_words::MatrixWords;
use crate::support::random_commands::RandomCommands;
use crate::support::spec_files::SpecFiles;
use crate::support::spec_schema::SpecSchema;
use proptest::prelude::ProptestConfig;
use proptest::prop_assert;
use proptest::prop_assert_eq;
use proptest::proptest;
use serde_json::Value;
use serde_json::json;

fn origin() -> Value {
    json!({"Fresh": {"instance": {"node": "3", "incarnation": "9"}}})
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn replay_of_a_log_of_any_sequence_rebuilds_every_receipt(commands in RandomCommands::sequence()) {
        // Arrange
        let lines = LogReplay::logged(&origin(), &commands);

        // Act
        let report = LogReplay::replay(&origin(), &lines);

        // Assert
        prop_assert!(SCHEMA.with(|schema| lines.iter().all(|line| schema.admits_step(line))));
        prop_assert_eq!((report.reconstructed, report.total), (lines.len(), lines.len()), "{:?}", report.departures);
        prop_assert!(report.gaps.is_empty());
    }
}

// The schema, compiled once a test thread rather than once a case.
thread_local! {
    static SCHEMA: SpecSchema = SpecSchema::new(SpecFiles::schema());
}

#[test]
fn replay_of_a_log_with_a_line_lost_finds_the_gap_and_rebuilds_up_to_it() {
    // Arrange
    let commands = [
        json!({"TrustAuthority": {"authority": "7", "keys": MatrixWords::keys(7, &[1])}}),
        json!({"FoundEpoch": {"epoch": "1", "members": MatrixWords::members(&[1, 2])}}),
        json!({"RevokeMember": {"member": "2"}}),
        json!({"ShowBooks": {}}),
    ];
    let mut lines = LogReplay::logged(&origin(), &commands);
    lines.remove(1);

    // Act
    let report = LogReplay::replay(&origin(), &lines);

    // Assert
    assert_eq!(report.gaps, vec![2]);
    assert_eq!((report.reconstructed, report.total), (1, 3));
}
