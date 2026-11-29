// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The property tier: random sequences of commands over a small world, the
// crate against the specification's model receipt by receipt, and the
// invariants around every call -- receipts one more on every call, no epoch
// ever changed once held, no more claims kept than the retention, no claim
// held on a revoked or unknown signer, a certified epoch holding the group key
// it brings or else its transcript's, which it takes, a refusal changing
// nothing and a refused credential only the admissions -- and
// the sequences themselves shown to reach every row of the matrix, so no
// property holds for want of its case. No failure is persisted: a case found is
// kept as a unit test instead.

use crate::support::both_sides::BothSides;
use crate::support::matrix_run::MatrixRun;
use crate::support::random_commands::RandomCommands;
use crate::support::spec_reader::SpecReader;
use crate::support::spec_writer::SpecWriter;
use padrino::command::Command;
use padrino::fresh::Fresh;
use padrino::instance_id::InstanceId;
use padrino::no_op_observer::NoOpObserver;
use padrino::origin::Origin;
use padrino::output::Output;
use padrino::padrino::Padrino;
use padrino::registry::checkpoint::Checkpoint;
use padrino_toy_scheme::toy_capabilities::ToyCapabilities;
use proptest::prelude::ProptestConfig;
use proptest::prop_assert;
use proptest::prop_assert_eq;
use proptest::proptest;
use proptest::strategy::Strategy;
use proptest::strategy::ValueTree;
use proptest::test_runner::TestRunner;
use serde_json::Value;
use std::collections::BTreeSet;

const RETENTION: u64 = 3;

fn decided(sequences: usize) -> BTreeSet<String> {
    let mut runner = TestRunner::deterministic();
    let mut rows = BTreeSet::new();
    for _ in 0..sequences {
        let commands = RandomCommands::sequence()
            .new_tree(&mut runner)
            .expect("a sequence")
            .current();
        let mut sides = BothSides::new();
        for command in &commands {
            rows.insert(sides.process(command).1.row);
        }
    }
    rows
}

fn fresh() -> Padrino {
    Padrino::new(
        Origin::Fresh(Fresh {
            instance: InstanceId {
                node: 1,
                incarnation: 1,
            },
            retention: Some(RETENTION),
        }),
        ToyCapabilities::singles(&[1, 2]),
        Box::new(NoOpObserver),
    )
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn process_of_any_sequence_agrees_with_the_model_on_every_receipt(commands in RandomCommands::sequence()) {
        // Arrange
        let mut sides = BothSides::new();

        // Act
        let answers: Vec<(Value, Value)> = commands
            .iter()
            .map(|command| {
                let (padrino, model) = sides.process(command);
                (padrino, model.receipt)
            })
            .collect();

        // Assert
        for (padrino, model) in answers {
            prop_assert_eq!(padrino, model);
        }
    }

    #[test]
    fn process_of_any_sequence_changes_nothing_on_a_refusal_but_a_credential_s_admissions(commands in RandomCommands::sequence()) {
        // Arrange & Act
        let steps = steps(&commands);

        // Assert
        for (before, command, output, after) in steps {
            let credential = matches!(command, Command::PresentCredential { .. });
            match output {
                Output::CommandRejected(_) => prop_assert_eq!(after, unchanged(&before)),
                Output::EvidenceFailed(_) if credential => {
                    prop_assert_eq!(&after.admissions[..before.admissions.len()], &before.admissions[..]);
                    prop_assert_eq!(after.admissions.len(), before.admissions.len() + 1);
                    prop_assert_eq!(Checkpoint { admissions: before.admissions.clone(), ..after }, unchanged(&before));
                }
                Output::EvidenceFailed(_) => prop_assert_eq!(after, unchanged(&before)),
                _ => {}
            }
        }
    }

    #[test]
    fn process_of_any_sequence_gives_a_certified_epoch_the_key_it_brings_or_its_transcript_s(commands in RandomCommands::sequence()) {
        // Arrange & Act
        let steps = steps(&commands);

        // Assert
        for (before, command, output, after) in steps {
            if let (Command::CertifyEpoch { epoch, group_key, .. }, Output::EpochCertified) = (command, output) {
                let pending = before.transcripts.iter().find(|transcript| transcript.epoch == epoch);
                let held = after.epochs.iter().find(|record| record.epoch == epoch).expect("certified");
                prop_assert_eq!(&held.group_key, &group_key.or(pending.map(|transcript| transcript.group_key.clone())));
                prop_assert!(after.transcripts.iter().all(|transcript| transcript.epoch != epoch));
            }
        }
    }

    #[test]
    fn process_of_any_sequence_holds_no_claim_on_a_revoked_or_unknown_signer(commands in RandomCommands::sequence()) {
        // Arrange & Act
        let steps = steps(&commands);

        // Assert
        for (before, command, output, _) in steps {
            if let (Command::VerifyClaim { epoch, .. }, Output::ClaimHeld { signers }) = (command, output) {
                let record = before.epochs.iter().find(|record| record.epoch == epoch);
                prop_assert!(record.is_some());
                let members = &record.expect("held").members;
                for signer in signers {
                    prop_assert!(members.iter().any(|member| member.id == signer));
                    prop_assert!(!before.revoked.contains(&signer));
                }
            }
        }
    }

    #[test]
    fn process_of_any_sequence_keeps_no_more_claims_than_its_retention(commands in RandomCommands::sequence()) {
        // Arrange & Act
        let steps = steps(&commands);

        // Assert
        for (_, _, _, after) in steps {
            let kept = after.verified.map_or(usize::MAX, |book| book.claims.len());
            prop_assert!(kept <= RETENTION as usize, "{} kept", kept);
        }
    }

    #[test]
    fn process_of_any_sequence_never_changes_an_epoch_once_held(commands in RandomCommands::sequence()) {
        // Arrange & Act
        let steps = steps(&commands);

        // Assert
        for (before, _, _, after) in steps {
            for record in &before.epochs {
                prop_assert!(after.epochs.contains(record), "{:?} changed", record);
            }
        }
    }

    #[test]
    fn process_of_any_sequence_numbers_each_receipt_one_more_than_the_last(commands in RandomCommands::sequence()) {
        // Arrange
        let mut padrino = fresh();

        // Act
        let numbers: Vec<Value> = commands
            .iter()
            .map(|command| SpecWriter::receipt(&padrino.process(SpecReader::command(command)))["number"].clone())
            .collect();

        // Assert
        let expected: Vec<Value> = (1..=commands.len()).map(|number| Value::String(number.to_string())).collect();
        prop_assert_eq!(numbers, expected);
    }
}

fn shown(output: Output) -> Checkpoint {
    match output {
        Output::BooksShown { checkpoint } => checkpoint,
        other => panic!("the books shown, not {other:?}"),
    }
}

// A call and the books around it: before, the command, its output, after.
type Step = (Checkpoint, Command, Output, Checkpoint);

// Every command of a sequence given to one instance, the books shown before
// and after each.
fn steps(commands: &[Value]) -> Vec<Step> {
    let mut padrino = fresh();
    let mut before = shown(padrino.process(Command::ShowBooks).output);
    commands
        .iter()
        .map(|value| {
            let command = SpecReader::command(value);
            let output = padrino.process(command.clone()).output;
            let after = shown(padrino.process(Command::ShowBooks).output);
            let step = (before.clone(), command, output, after.clone());
            before = after;
            step
        })
        .collect()
}

// The books after a call that changed nothing: the same, two receipts on --
// the call's and the ShowBooks's that shows them.
fn unchanged(before: &Checkpoint) -> Checkpoint {
    Checkpoint {
        next_receipt: before.next_receipt + 2,
        ..before.clone()
    }
}

#[test]
fn sequence_of_random_commands_decides_by_every_row_of_the_matrix() {
    // Arrange & Act
    let rows = decided(1024);

    // Assert
    let missing: Vec<String> = MatrixRun::all_rows().difference(&rows).cloned().collect();
    assert!(missing.is_empty(), "{missing:#?}");
}
