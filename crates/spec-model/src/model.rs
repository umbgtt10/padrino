// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::string::String;
use alloc::vec::Vec;
use serde_json::Value;
use serde_json::json;

use crate::answer::Answer;
use crate::call::Call;
use crate::encoding::Encoding;
use crate::records::instance_state::InstanceState;
use crate::rules::book_rows::BookRows;
use crate::rules::changes::Changes;
use crate::rules::effect_rows::EffectRows;
use crate::rules::evidence_rows::EvidenceRows;
use crate::rules::form_rows::FormRows;
use crate::rules::shape_rows::ShapeRows;
use crate::rules::transcript_rows::TranscriptRows;
use crate::table::decision_table::DecisionTable;

// An instance as the specification states it: created from its origin,
// injected with the schemes it may verify in, and answering each command,
// given in the specification's encoding, with the receipt the first of its rows
// that applies gives it (§3) -- numbered one more than the last, whatever the
// row -- then changed as that row says. The rows are asked of the books as they
// will be after the call, so that a checkpoint shows the state after its own
// call (§15); no row asks the receipt number.
pub struct Model {
    table: DecisionTable,
    state: InstanceState,
    injected: Vec<u64>,
}

impl Model {
    #[must_use]
    pub fn new(table: DecisionTable, state: InstanceState, injected: Vec<u64>) -> Self {
        Self {
            table,
            state,
            injected,
        }
    }

    pub fn process(&mut self, command: &Value) -> Answer {
        let call = Call::from_value(command);
        let number = self.state.next_receipt;
        let counted = InstanceState {
            next_receipt: number + 1,
            ..self.state.clone()
        };
        let (row, carried) = self
            .table
            .rows_for(call.name())
            .into_iter()
            .find_map(|row| {
                FormRows::answer(&row.id, &call)
                    .or_else(|| BookRows::answer(&row.id, &call, &counted))
                    .or_else(|| EvidenceRows::answer(&row.id, &call, &counted, &self.injected))
                    .or_else(|| ShapeRows::answer(&row.id, &call, &counted))
                    .or_else(|| TranscriptRows::answer(&row.id, &call, &counted, &self.injected))
                    .or_else(|| EffectRows::answer(&row.id, &call, &counted))
                    .map(|carried| (row, carried))
            })
            .expect("every command has a row that applies");
        let output = Encoding::variant(
            &row.output,
            match &row.reason {
                Some(reason) => Encoding::variant(reason, carried),
                None => carried,
            },
        );
        self.state = Changes::applied(&row.id, &output, &call, &counted);
        Answer {
            row: String::from(&row.id),
            receipt: json!({"number": Encoding::number(number), "output": output}),
        }
    }
}
