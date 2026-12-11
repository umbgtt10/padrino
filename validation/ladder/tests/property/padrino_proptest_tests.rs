// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The property tier: random sequences of commands over a small world, the
// crate against the specification's model receipt by receipt, and the
// invariants around every call -- receipts one more on every call, no epoch
// ever changed once held, no more claims kept than the retention, no more
// admissions than their bound, the latest held, and every answer alike under
// it, no claim held on a revoked or unknown signer, a certified epoch holding
// the group key it brings or else its transcript's, which it takes, a refusal
// changing nothing and a refused credential only the admissions -- and the
// sequences themselves shown to reach every row of the matrix and to pass the
// admissions bound, so no property holds for want of its case. No failure is
// persisted: a case found is kept as a unit test instead.

use crate::support::both_sides::BothSides;
use crate::support::matrix_run::MatrixRun;
use crate::support::random_commands::RandomCommands;
use crate::support::situations::Situations;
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

const ADMISSIONS_BOUND: u64 = 1;
const RETENTION: u64 = 3;

fn decided(sequences: usize) -> BTreeSet<String> {
    let mut runner = TestRunner::deterministic();
    let mut rows = BTreeSet::new();
    let origins = origins();
    for sequence in 0..sequences {
        let commands = RandomCommands::sequence()
            .new_tree(&mut runner)
            .expect("a sequence")
            .current();
        let mut sides = BothSides::new(&origins[sequence % origins.len()]);
        for command in &commands {
            rows.insert(sides.process(command).1.row);
        }
    }
    rows
}

fn fresh(admissions_bound: Option<u64>) -> Padrino {
    Padrino::new(
        Origin::Fresh(Fresh {
            instance: InstanceId {
                node: 1,
                incarnation: 1,
            },
            retention: Some(RETENTION),
            admissions_bound,
            ascending_epochs: false,
            epochs_bound: None,
        }),
        ToyCapabilities::singles(&[1, 2]),
        Box::new(NoOpObserver),
    )
}

// The origins the sequences are run from in turn: consecutive epochs, epochs
// ascending with gaps, and epochs held under a bound of 1 (§2, §5).
fn origins() -> Vec<Value> {
    let ascending = {
        let mut origin = Situations::origin(None);
        origin["Fresh"]["ascending_epochs"] = Value::Bool(true);
        origin
    };
    let bounded = {
        let mut origin = Situations::origin(None);
        origin["Fresh"]["epochs_bound"] = Value::String(String::from("1"));
        origin
    };
    vec![Situations::origin(None), ascending, bounded]
}

// How many of the sequences given record more credentials than the admissions
// bound keeps.
fn passing(sequences: usize) -> usize {
    let mut runner = TestRunner::deterministic();
    (0..sequences)
        .filter(|_| {
            let commands = RandomCommands::sequence()
                .new_tree(&mut runner)
                .expect("a sequence")
                .current();
            steps(&commands, None)
                .last()
                .is_some_and(|(_, _, _, after)| after.admissions.len() > ADMISSIONS_BOUND as usize)
        })
        .count()
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn process_of_any_sequence_agrees_with_the_model_on_every_receipt(commands in RandomCommands::sequence()) {
        // Arrange
        let mut sides = BothSides::new(&Situations::origin(None));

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
    fn process_of_any_sequence_answers_alike_whatever_the_admissions_bound(commands in RandomCommands::sequence()) {
        // Arrange & Act
        let unbounded = steps(&commands, None);
        let bounded = steps(&commands, Some(ADMISSIONS_BOUND));

        // Assert
        for ((_, _, output, all), (_, _, answered, after)) in unbounded.into_iter().zip(bounded) {
            if !matches!(output, Output::BooksShown { .. }) {
                prop_assert_eq!(answered, output);
            }
            prop_assert_eq!(Checkpoint { admissions: all.admissions.clone(), admissions_bound: None, ascending_epochs: false, epochs_bound: None, ..after }, all);
        }
    }

    #[test]
    fn process_of_any_sequence_changes_nothing_on_a_refusal_but_a_credential_s_admissions(commands in RandomCommands::sequence()) {
        // Arrange & Act
        let steps = steps(&commands, None);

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
        let steps = steps(&commands, None);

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
        let steps = steps(&commands, None);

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
    fn process_of_any_sequence_keeps_no_more_admissions_than_its_bound_the_latest_held(commands in RandomCommands::sequence()) {
        // Arrange & Act
        let unbounded = steps(&commands, None);
        let bounded = steps(&commands, Some(ADMISSIONS_BOUND));

        // Assert
        for ((_, _, _, all), (_, _, _, after)) in unbounded.into_iter().zip(bounded) {
            let forgotten = all.admissions.len().saturating_sub(ADMISSIONS_BOUND as usize);
            prop_assert!(after.admissions.len() <= ADMISSIONS_BOUND as usize, "{} held", after.admissions.len());
            prop_assert_eq!(&after.admissions[..], &all.admissions[forgotten..]);
        }
    }

    #[test]
    fn process_of_any_sequence_keeps_no_more_claims_than_its_retention(commands in RandomCommands::sequence()) {
        // Arrange & Act
        let steps = steps(&commands, None);

        // Assert
        for (_, _, _, after) in steps {
            let kept = after.verified.map_or(usize::MAX, |book| book.claims.len());
            prop_assert!(kept <= RETENTION as usize, "{} kept", kept);
        }
    }

    #[test]
    fn process_of_any_sequence_never_changes_an_epoch_once_held(commands in RandomCommands::sequence()) {
        // Arrange & Act
        let steps = steps(&commands, None);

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
        let mut padrino = fresh(None);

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

// Every command of a sequence given to one instance, its admissions bounded as
// given, the books shown before and after each.
fn steps(commands: &[Value], admissions_bound: Option<u64>) -> Vec<Step> {
    let mut padrino = fresh(admissions_bound);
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

#[test]
fn sequence_of_random_commands_records_more_credentials_than_the_admissions_bound() {
    // Arrange & Act
    let passed = passing(1024);

    // Assert
    assert!(passed >= 64, "{passed} of 1024 sequences pass the bound");
}
