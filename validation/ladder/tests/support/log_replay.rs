// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::recording_observer::Calls;
use crate::support::recording_observer::RecordingObserver;
use crate::support::replay_report::ReplayReport;
use crate::support::spec_reader::SpecReader;
use crate::support::spec_writer::SpecWriter;
use padrino::no_op_observer::NoOpObserver;
use padrino::padrino::Padrino;
use padrino_toy_scheme::toy_capabilities::ToyCapabilities;
use serde_json::Value;
use serde_json::json;

const SCHEMES: [u64; 2] = [1, 2];

// A log -- an origin and lines in the specification's step form, a command
// and the receipt it was answered with -- written from what an instance's
// observer was told, and replayed into a fresh instance of the same origin:
// each line's command given, its receipt compared, and the gaps in the
// receipts' numbers found. A line lost is a gap; the lines after it are
// replayed as they come, and whether they rebuild is the report's to say.
pub struct LogReplay;

impl LogReplay {
    // The log the commands leave, as the observer was told of each call.
    pub fn logged(origin: &Value, commands: &[Value]) -> Vec<Value> {
        let calls = Calls::default();
        let mut padrino = Padrino::new(
            SpecReader::origin(origin),
            ToyCapabilities::singles(&SCHEMES),
            Box::new(RecordingObserver::new(calls.clone())),
        );
        for command in commands {
            let _ = padrino.process(SpecReader::command(command));
        }
        let receipts: Vec<Value> = calls
            .borrow()
            .iter()
            .map(|(_, receipt)| SpecWriter::receipt(receipt))
            .collect();
        commands
            .iter()
            .zip(receipts)
            .map(|(command, receipt)| json!({"command": command, "receipt": receipt}))
            .collect()
    }

    pub fn replay(origin: &Value, lines: &[Value]) -> ReplayReport {
        let mut padrino = Padrino::new(
            SpecReader::origin(origin),
            ToyCapabilities::singles(&SCHEMES),
            Box::new(NoOpObserver),
        );
        let mut departures = Vec::new();
        let mut reconstructed = 0;
        for line in lines {
            let answered =
                SpecWriter::receipt(&padrino.process(SpecReader::command(&line["command"])));
            if answered == line["receipt"] {
                reconstructed += 1;
            } else {
                departures.push(format!(
                    "{}: answered {answered}",
                    line["receipt"]["number"]
                ));
            }
        }
        ReplayReport {
            reconstructed,
            total: lines.len(),
            gaps: Self::gaps(lines),
            departures,
        }
    }

    fn gaps(lines: &[Value]) -> Vec<u64> {
        let numbers: Vec<u64> = lines
            .iter()
            .map(|line| {
                line["receipt"]["number"]
                    .as_str()
                    .and_then(|digits| digits.parse().ok())
                    .expect("a receipt's number")
            })
            .collect();
        numbers
            .windows(2)
            .flat_map(|pair| pair[0] + 1..pair[1])
            .collect()
    }
}
