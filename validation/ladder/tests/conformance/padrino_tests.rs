// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The conformance tier, the crate: every vector run against padrino through its
// one entry point, injected with the toy scheme for schemes 1 and 2 and no
// other (§17) -- each step's receipt, the closing ShowBooks's checkpoint, the
// same answered whether the scheme checks one signature at a time or in batches
// (P1-ADR-BatchesAnswerAsSingles), and every call reported to the observer as
// it was answered.

use crate::support::recording_observer::Calls;
use crate::support::recording_observer::RecordingObserver;
use crate::support::spec_files::SpecFiles;
use crate::support::spec_reader::SpecReader;
use crate::support::spec_writer::SpecWriter;
use crate::support::toy_scheme::ToyScheme;
use padrino::command::Command;
use padrino::no_op_observer::NoOpObserver;
use padrino::padrino::Padrino;
use padrino::traits::observer::Observer;
use padrino::traits::signature_batches::SignatureBatches;
use padrino::traits::single_signatures::SingleSignatures;
use padrino::verification::capabilities::Capabilities;
use serde_json::Value;
use serde_json::json;

fn capabilities(batched: bool) -> Capabilities {
    let schemes = || [ToyScheme::new(1), ToyScheme::new(2)];
    if batched {
        Capabilities {
            singles: vec![],
            batches: schemes()
                .map(|scheme| Box::new(scheme) as Box<dyn SignatureBatches>)
                .into(),
        }
    } else {
        Capabilities {
            singles: schemes()
                .map(|scheme| Box::new(scheme) as Box<dyn SingleSignatures>)
                .into(),
            batches: vec![],
        }
    }
}

fn departures(name: &str, vector: &Value, batched: bool) -> Vec<String> {
    let mut padrino = instance(vector, capabilities(batched), Box::new(NoOpObserver));
    let mut found: Vec<String> = steps(vector)
        .iter()
        .enumerate()
        .filter_map(|(index, step)| {
            let answered =
                SpecWriter::receipt(&padrino.process(SpecReader::command(&step["command"])));
            (answered != step["receipt"]).then(|| {
                format!(
                    "{name}, step {}: padrino answers {answered}, the vector {}",
                    index + 1,
                    step["receipt"]
                )
            })
        })
        .collect();
    let closing = SpecWriter::receipt(&padrino.process(Command::ShowBooks));
    let expected = json!({"BooksShown": {"checkpoint": vector["final"]}});
    if closing["output"] != expected {
        found.push(format!(
            "{name}: padrino closes with {}, the vector {expected}",
            closing["output"]
        ));
    }
    found
}

fn instance(vector: &Value, capabilities: Capabilities, observer: Box<dyn Observer>) -> Padrino {
    Padrino::new(
        SpecReader::origin(&vector["origin"]),
        capabilities,
        observer,
    )
}

fn misreport(name: &str, vector: &Value) -> Option<String> {
    let calls = Calls::default();
    let mut padrino = instance(
        vector,
        capabilities(false),
        Box::new(RecordingObserver::new(calls.clone())),
    );
    let answered: Vec<Value> = steps(vector)
        .iter()
        .map(|step| {
            let command = SpecReader::command(&step["command"]);
            let receipt = padrino.process(command.clone());
            json!([format!("{command:?}"), SpecWriter::receipt(&receipt)])
        })
        .collect();
    let reported: Vec<Value> = calls
        .borrow()
        .iter()
        .map(|(command, receipt)| json!([format!("{command:?}"), SpecWriter::receipt(receipt)]))
        .collect();
    (reported != answered).then(|| format!("{name}: reported {reported:?}, answered {answered:?}"))
}

fn steps(vector: &Value) -> &Vec<Value> {
    vector["steps"].as_array().expect("a vector's steps")
}

#[test]
fn process_of_every_vector_answers_its_receipts_and_its_final_state() {
    // Arrange
    let vectors = SpecFiles::vectors();

    // Act
    let found: Vec<String> = vectors
        .iter()
        .flat_map(|(name, vector)| departures(name, vector, false))
        .collect();

    // Assert
    assert_eq!(vectors.len(), 135);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn process_of_every_vector_answers_the_same_checked_in_batches() {
    // Arrange
    let vectors = SpecFiles::vectors();

    // Act
    let found: Vec<String> = vectors
        .iter()
        .flat_map(|(name, vector)| departures(name, vector, true))
        .collect();

    // Assert
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn process_of_every_vector_reports_each_call_as_it_was_answered() {
    // Arrange
    let vectors = SpecFiles::vectors();

    // Act
    let found: Vec<String> = vectors
        .iter()
        .filter_map(|(name, vector)| misreport(name, vector))
        .collect();

    // Assert
    assert!(found.is_empty(), "{found:#?}");
}
