// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::toy_batches::ToyBatches;
use crate::support::toy_groups::ToyGroups;
use crate::support::toy_signature::ToySignature;
use crate::support::toy_singles::ToySingles;
use padrino::traits::aggregate_signatures::AggregateSignatures;
use padrino::traits::decryption_shares::DecryptionShares;
use padrino::traits::key_generations::KeyGenerations;
use padrino::traits::signature_batches::SignatureBatches;
use padrino::traits::single_signatures::SingleSignatures;
use padrino::traits::threshold_signatures::ThresholdSignatures;
use padrino::verification::capabilities::Capabilities;
use padrino::verification::keyed_signature::KeyedSignature;
use padrino::verification::verifier::Verifier;
use std::cell::Cell;
use std::ptr::eq;
use std::rc::Rc;

const KEY: &[u8] = &[0x0a];
const STATEMENT: &[u8] = b"statement";

fn batches(scheme: u64, counted: &Rc<Cell<usize>>, left_out: usize) -> Box<dyn SignatureBatches> {
    Box::new(ToyBatches::new(scheme, Rc::clone(counted), left_out))
}

fn counter() -> Rc<Cell<usize>> {
    Rc::new(Cell::new(0))
}

fn signed(signer: u64, scheme: u64, bytes: &[u8]) -> KeyedSignature<'_> {
    KeyedSignature {
        signer,
        scheme,
        key: KEY,
        bytes,
    }
}

fn singles(scheme: u64, counted: &Rc<Cell<usize>>) -> Box<dyn SingleSignatures> {
    Box::new(ToySingles::new(scheme, Rc::clone(counted)))
}

#[test]
fn failing_checks_a_scheme_in_one_batch_when_batches_are_injected() {
    // Arrange
    let (asked, batched) = (counter(), counter());
    let capabilities = Capabilities {
        singles: vec![singles(1, &asked)],
        batches: vec![batches(1, &batched, 0)],
        aggregates: vec![],
        thresholds: vec![],
        generations: vec![],
        decryptions: vec![],
    };
    let genuine = ToySignature::of(KEY, STATEMENT);
    let signatures = [
        signed(2, 1, &genuine),
        signed(5, 1, &[]),
        signed(3, 1, &genuine),
    ];

    // Act
    let failing = Verifier::new(&capabilities).failing(STATEMENT, &signatures);

    // Assert
    assert_eq!(failing, Some(5));
    assert_eq!([batched.get(), asked.get()], [1, 0]);
}

#[test]
fn failing_checks_a_scheme_one_by_one_without_batches() {
    // Arrange
    let asked = counter();
    let capabilities = Capabilities {
        singles: vec![singles(1, &asked)],
        batches: vec![],
        aggregates: vec![],
        thresholds: vec![],
        generations: vec![],
        decryptions: vec![],
    };
    let genuine = ToySignature::of(KEY, STATEMENT);
    let signatures = [signed(2, 1, &genuine), signed(3, 1, &genuine)];

    // Act
    let failing = Verifier::new(&capabilities).failing(STATEMENT, &signatures);

    // Assert
    assert_eq!(failing, None);
    assert_eq!(asked.get(), 2);
}

#[test]
fn failing_checks_each_scheme_with_its_own_capability() {
    // Arrange
    let (asked, batched) = (counter(), counter());
    let capabilities = Capabilities {
        singles: vec![singles(1, &asked)],
        batches: vec![batches(2, &batched, 0)],
        aggregates: vec![],
        thresholds: vec![],
        generations: vec![],
        decryptions: vec![],
    };
    let signatures = [signed(6, 1, &[]), signed(4, 2, &[]), signed(7, 2, &[])];

    // Act
    let failing = Verifier::new(&capabilities).failing(STATEMENT, &signatures);

    // Assert
    assert_eq!(failing, Some(4));
    assert_eq!([asked.get(), batched.get()], [1, 1]);
}

#[test]
fn failing_counts_a_signature_a_batch_leaves_unanswered_as_failing() {
    // Arrange
    let batched = counter();
    let capabilities = Capabilities {
        singles: vec![],
        batches: vec![batches(1, &batched, 1)],
        aggregates: vec![],
        thresholds: vec![],
        generations: vec![],
        decryptions: vec![],
    };
    let genuine = ToySignature::of(KEY, STATEMENT);
    let signatures = [signed(2, 1, &genuine), signed(9, 1, &genuine)];

    // Act
    let failing = Verifier::new(&capabilities).failing(STATEMENT, &signatures);

    // Assert
    assert_eq!(failing, Some(9));
}

#[test]
fn failing_of_a_scheme_not_injected_counts_its_signatures_as_failing() {
    // Arrange
    let capabilities = Capabilities {
        singles: vec![singles(1, &counter())],
        batches: vec![],
        aggregates: vec![],
        thresholds: vec![],
        generations: vec![],
        decryptions: vec![],
    };
    let genuine = ToySignature::of(KEY, STATEMENT);
    let signatures = [signed(4, 3, &genuine), signed(2, 3, &genuine)];

    // Act
    let failing = Verifier::new(&capabilities).failing(STATEMENT, &signatures);

    // Assert
    assert_eq!(failing, Some(2));
}

#[test]
fn failing_of_forged_signatures_is_the_lowest_signer_at_fault() {
    // Arrange
    let asked = counter();
    let capabilities = Capabilities {
        singles: vec![singles(1, &asked)],
        batches: vec![],
        aggregates: vec![],
        thresholds: vec![],
        generations: vec![],
        decryptions: vec![],
    };
    let genuine = ToySignature::of(KEY, STATEMENT);
    let forged = ToySignature::of(&[0x0b], STATEMENT);
    let signatures = [
        signed(5, 1, &forged),
        signed(3, 1, &forged),
        signed(2, 1, &genuine),
    ];

    // Act
    let failing = Verifier::new(&capabilities).failing(STATEMENT, &signatures);

    // Assert
    assert_eq!(failing, Some(3));
}

#[test]
fn failing_uses_the_first_of_two_capabilities_of_one_kind() {
    // Arrange
    let (first, second) = (counter(), counter());
    let capabilities = Capabilities {
        singles: vec![singles(1, &first), singles(1, &second)],
        batches: vec![],
        aggregates: vec![],
        thresholds: vec![],
        generations: vec![],
        decryptions: vec![],
    };
    let genuine = ToySignature::of(KEY, STATEMENT);

    // Act
    let failing = Verifier::new(&capabilities).failing(STATEMENT, &[signed(2, 1, &genuine)]);

    // Assert
    assert_eq!(failing, None);
    assert_eq!([first.get(), second.get()], [1, 0]);
}

#[test]
fn first_of_aggregates_and_thresholds_is_the_first_injected_for_the_scheme_or_none() {
    // Arrange
    let capabilities = Capabilities {
        singles: vec![],
        batches: vec![],
        aggregates: vec![Box::new(ToyGroups::new(1)), Box::new(ToyGroups::new(1))],
        thresholds: vec![Box::new(ToyGroups::new(2))],
        generations: vec![],
        decryptions: vec![],
    };
    let aggregate = |scheme: u64| {
        Verifier::first(
            &capabilities.aggregates,
            scheme,
            AggregateSignatures::scheme,
        )
    };
    let threshold = |scheme: u64| {
        Verifier::first(
            &capabilities.thresholds,
            scheme,
            ThresholdSignatures::scheme,
        )
    };

    // Act
    let found = [
        aggregate(1).map(AggregateSignatures::scheme),
        aggregate(2).map(AggregateSignatures::scheme),
        threshold(2).map(ThresholdSignatures::scheme),
        threshold(1).map(ThresholdSignatures::scheme),
    ];

    // Assert
    assert_eq!(found, [Some(1), None, Some(2), None]);
    assert!(eq(
        aggregate(1).expect("an aggregate capability"),
        capabilities.aggregates[0].as_ref()
    ));
}

#[test]
fn first_of_key_generations_and_decryption_shares_is_the_first_injected_for_the_scheme_or_none() {
    // Arrange
    let capabilities = Capabilities {
        singles: vec![],
        batches: vec![],
        aggregates: vec![],
        thresholds: vec![],
        generations: vec![Box::new(ToyGroups::new(1)), Box::new(ToyGroups::new(1))],
        decryptions: vec![Box::new(ToyGroups::new(2))],
    };
    let generation =
        |scheme: u64| Verifier::first(&capabilities.generations, scheme, KeyGenerations::scheme);
    let decryption =
        |scheme: u64| Verifier::first(&capabilities.decryptions, scheme, DecryptionShares::scheme);

    // Act
    let found = [
        generation(1).map(KeyGenerations::scheme),
        generation(2).map(KeyGenerations::scheme),
        decryption(2).map(DecryptionShares::scheme),
        decryption(1).map(DecryptionShares::scheme),
    ];

    // Assert
    assert_eq!(found, [Some(1), None, Some(2), None]);
    assert!(eq(
        generation(1).expect("a key generation capability"),
        capabilities.generations[0].as_ref()
    ));
}

#[test]
fn injects_of_a_scheme_holds_with_either_capability_and_not_without() {
    // Arrange
    let capabilities = Capabilities {
        singles: vec![singles(1, &counter())],
        batches: vec![batches(2, &counter(), 0)],
        aggregates: vec![],
        thresholds: vec![],
        generations: vec![],
        decryptions: vec![],
    };
    let verifier = Verifier::new(&capabilities);

    // Act
    let injected = [
        verifier.injects(1),
        verifier.injects(2),
        verifier.injects(3),
    ];

    // Assert
    assert_eq!(injected, [true, true, false]);
}
