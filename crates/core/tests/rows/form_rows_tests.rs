// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::key::Key;
use padrino::member::Member;
use padrino::rejection::Rejection;
use padrino::rows::form_rows::FormRows;
use padrino::warrants::evidence::Evidence;
use padrino::warrants::share::Share;
use padrino::warrants::signature::Signature;

fn keys(schemes: &[u64]) -> Vec<Key> {
    schemes
        .iter()
        .map(|scheme| Key {
            scheme: *scheme,
            bytes: vec![],
        })
        .collect()
}

fn member(id: u64, schemes: &[u64]) -> Member {
    Member {
        id,
        keys: keys(schemes),
    }
}

fn signed_by(signers: &[u64]) -> Evidence {
    Evidence::Individual {
        signatures: signers
            .iter()
            .map(|signer| Signature {
                signer: *signer,
                scheme: 1,
                bytes: vec![],
            })
            .collect(),
    }
}

#[test]
fn evidence_aggregating_no_signer_or_one_twice_is_rejected() {
    // Arrange
    let aggregate = |signers: Vec<u64>| Evidence::Aggregate {
        scheme: 1,
        signers,
        signature: vec![],
    };

    // Act
    let forms = [
        FormRows::evidence(&aggregate(vec![])),
        FormRows::evidence(&aggregate(vec![4, 2, 4])),
    ];

    // Assert
    assert_eq!(
        forms,
        [
            Err(Rejection::NoSignatures),
            Err(Rejection::RepeatedSigner { signer: 4 })
        ]
    );
}

#[test]
fn evidence_of_a_threshold_signature_is_well_formed() {
    // Arrange & Act
    let form = FormRows::evidence(&Evidence::Threshold { signature: vec![] });

    // Assert
    assert_eq!(form, Ok(()));
}

#[test]
fn evidence_of_distinct_signers_is_well_formed() {
    // Arrange & Act
    let form = FormRows::evidence(&signed_by(&[3, 1]));

    // Assert
    assert_eq!(form, Ok(()));
}

#[test]
fn evidence_of_no_signatures_is_rejected_as_none() {
    // Arrange & Act
    let form = FormRows::evidence(&signed_by(&[]));

    // Assert
    assert_eq!(form, Err(Rejection::NoSignatures));
}

#[test]
fn evidence_repeating_signers_is_rejected_naming_the_lowest() {
    // Arrange & Act
    let form = FormRows::evidence(&signed_by(&[5, 3, 5, 3]));

    // Assert
    assert_eq!(form, Err(Rejection::RepeatedSigner { signer: 3 }));
}

#[test]
fn keys_of_distinct_schemes_or_none_are_well_formed() {
    // Arrange & Act
    let forms = [FormRows::keys(&keys(&[2, 1])), FormRows::keys(&keys(&[]))];

    // Assert
    assert_eq!(forms, [Ok(()), Ok(())]);
}

#[test]
fn keys_repeating_schemes_are_rejected_naming_the_lowest() {
    // Arrange & Act
    let form = FormRows::keys(&keys(&[2, 1, 2, 1]));

    // Assert
    assert_eq!(form, Err(Rejection::RepeatedScheme { scheme: 1 }));
}

#[test]
fn members_of_distinct_ids_and_schemes_are_well_formed() {
    // Arrange & Act
    let form = FormRows::members(&[member(2, &[1, 2]), member(1, &[])]);

    // Assert
    assert_eq!(form, Ok(()));
}

#[test]
fn members_of_none_are_rejected_as_none() {
    // Arrange & Act
    let form = FormRows::members(&[]);

    // Assert
    assert_eq!(form, Err(Rejection::NoMembers));
}

#[test]
fn members_repeating_a_member_are_rejected_naming_the_lowest_before_any_scheme() {
    // Arrange & Act
    let form = FormRows::members(&[
        member(4, &[1, 1]),
        member(2, &[1, 1]),
        member(4, &[]),
        member(2, &[]),
    ]);

    // Assert
    assert_eq!(form, Err(Rejection::RepeatedMember { member: 2 }));
}

#[test]
fn members_repeating_schemes_are_rejected_naming_the_lowest_scheme_any_repeats() {
    // Arrange & Act
    let form = FormRows::members(&[member(1, &[3, 3]), member(2, &[2, 1, 2])]);

    // Assert
    assert_eq!(form, Err(Rejection::RepeatedScheme { scheme: 2 }));
}

#[test]
fn shares_of_none_or_repeating_a_signer_are_rejected_and_of_distinct_signers_well_formed() {
    // Arrange
    let share = |signer: u64| Share {
        signer,
        bytes: vec![],
    };

    // Act
    let forms = [
        FormRows::shares(&[]),
        FormRows::shares(&[share(3), share(2), share(3)]),
        FormRows::shares(&[share(3), share(2)]),
    ];

    // Assert
    assert_eq!(
        forms,
        [
            Err(Rejection::NoSignatures),
            Err(Rejection::RepeatedSigner { signer: 3 }),
            Ok(())
        ]
    );
}
