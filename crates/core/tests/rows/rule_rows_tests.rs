// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::failure::Failure;
use padrino::rows::rule_rows::RuleRows;
use padrino::warrants::rule::Rule;

#[test]
fn met_by_threshold_holds_up_to_it_and_never_of_a_signer_named() {
    // Arrange & Act
    let answers = [
        RuleRows::met_by_threshold(Rule::AtLeast { signers: 2 }, 2),
        RuleRows::met_by_threshold(Rule::AtLeast { signers: 3 }, 2),
        RuleRows::met_by_threshold(Rule::Named { signer: 1 }, 2),
        RuleRows::met_by_threshold(Rule::AnyMember, 2),
    ];

    // Assert
    assert_eq!(
        answers,
        [
            Ok(()),
            Err(Failure::RuleNotMet { signers: 2 }),
            Err(Failure::NamedSignerAbsent { signer: 1 }),
            Ok(())
        ]
    );
}

#[test]
fn met_of_a_quorum_holds_at_its_count_and_fails_short_of_it() {
    // Arrange & Act
    let answers = [
        RuleRows::met(Rule::AtLeast { signers: 2 }, &[1, 3]),
        RuleRows::met(Rule::AtLeast { signers: 3 }, &[1, 3]),
    ];

    // Assert
    assert_eq!(answers, [Ok(()), Err(Failure::RuleNotMet { signers: 2 })]);
}

#[test]
fn met_of_a_signer_named_holds_when_the_signers_name_it_alone() {
    // Arrange & Act
    let answers = [
        RuleRows::met(Rule::Named { signer: 3 }, &[1, 3]),
        RuleRows::met(Rule::Named { signer: 2 }, &[1, 3]),
    ];

    // Assert
    assert_eq!(
        answers,
        [Ok(()), Err(Failure::NamedSignerAbsent { signer: 2 })]
    );
}

#[test]
fn met_of_any_member_holds_of_any_signers() {
    // Arrange & Act
    let answer = RuleRows::met(Rule::AnyMember, &[4]);

    // Assert
    assert_eq!(answer, Ok(()));
}
