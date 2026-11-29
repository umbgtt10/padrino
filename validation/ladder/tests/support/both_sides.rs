// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::spec_files::SpecFiles;
use crate::support::spec_reader::SpecReader;
use crate::support::spec_writer::SpecWriter;
use padrino::no_op_observer::NoOpObserver;
use padrino::padrino::Padrino;
use padrino_spec_model::answer::Answer;
use padrino_spec_model::model::Model;
use padrino_spec_model::origin::Origin;
use padrino_spec_model::table::decision_table::DecisionTable;
use padrino_toy_scheme::toy_capabilities::ToyCapabilities;
use serde_json::Value;
use serde_json::json;

const SCHEMES: [u64; 2] = [1, 2];

// The crate and the model side by side, created fresh alike -- keeping up to
// three verified claims -- and injected with the toy scheme for schemes 1 and 2: each command given to both, in the
// specification's JSON, and both answers returned -- the crate's receipt as
// the specification writes it, and the model's answer, its row beside it.
pub struct BothSides {
    padrino: Padrino,
    model: Model,
}

impl BothSides {
    pub fn new() -> Self {
        let origin =
            json!({"Fresh": {"instance": {"node": "1", "incarnation": "1"}, "retention": "3"}});
        Self {
            padrino: Padrino::new(
                SpecReader::origin(&origin),
                ToyCapabilities::singles(&SCHEMES),
                Box::new(NoOpObserver),
            ),
            model: Model::new(
                MATRIX.with(DecisionTable::from_value),
                Origin::state(&origin),
                SCHEMES.to_vec(),
            ),
        }
    }

    pub fn process(&mut self, command: &Value) -> (Value, Answer) {
        let receipt = SpecWriter::receipt(&self.padrino.process(SpecReader::command(command)));
        (receipt, self.model.process(command))
    }
}

// The decision table's file, read once a test thread: the matrix tier creates
// both sides for every situation it sets them in.
thread_local! {
    static MATRIX: Value = SpecFiles::matrix();
}
