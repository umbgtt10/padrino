// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::both_sides::BothSides;
use crate::support::spec_files::SpecFiles;
use serde_json::Value;
use serde_json::json;
use std::collections::BTreeSet;

// Cases run from both sides: each a situation -- its name, its origin and the
// commands that set it up -- and a command asked in it. Every receipt must agree, the
// setup's and the command's, and so must the checkpoint after. What is
// returned is every departure, and the rows the model decided the commands by.
pub struct MatrixRun {
    departures: Vec<String>,
    rows: BTreeSet<String>,
}

impl MatrixRun {
    pub fn of(situations: &[(&str, Value, Vec<Value>)], commands: &[Value]) -> Self {
        let mut run = Self {
            departures: Vec::new(),
            rows: BTreeSet::new(),
        };
        for (name, origin, setup) in situations {
            for command in commands {
                run.case(name, origin, setup, command);
            }
        }
        run
    }

    pub fn departures(&self) -> &[String] {
        &self.departures
    }

    // The ids of every row of the matrix.
    pub fn all_rows() -> BTreeSet<String> {
        SpecFiles::matrix()["rows"]
            .as_array()
            .expect("the matrix's rows")
            .iter()
            .map(|row| String::from(row["id"].as_str().expect("a row's id")))
            .collect()
    }

    // The ids of the matrix's rows that answer a command.
    pub fn rows_of(command: &str) -> BTreeSet<String> {
        SpecFiles::matrix()["rows"]
            .as_array()
            .expect("the matrix's rows")
            .iter()
            .filter(|row| {
                row["commands"]
                    .as_array()
                    .expect("a row's commands")
                    .contains(&json!(command))
            })
            .map(|row| String::from(row["id"].as_str().expect("a row's id")))
            .collect()
    }

    pub fn rows(&self) -> &BTreeSet<String> {
        &self.rows
    }

    fn case(&mut self, name: &str, origin: &Value, setup: &[Value], command: &Value) {
        let mut sides = BothSides::new(origin);
        for step in setup {
            let (padrino, model) = sides.process(step);
            if padrino != model.receipt {
                self.departures.push(format!(
                    "{name}, setting up {step}: padrino {padrino}, the model {}",
                    model.receipt
                ));
            }
        }
        let (padrino, model) = sides.process(command);
        if padrino != model.receipt {
            self.departures.push(format!(
                "{name}, {command}: padrino {padrino}, the model {}",
                model.receipt
            ));
        }
        self.rows.insert(model.row);
        let (padrino, model) = sides.process(&json!({"ShowBooks": {}}));
        if padrino != model.receipt {
            self.departures.push(format!(
                "{name}, after {command}: padrino {padrino}, the model {}",
                model.receipt
            ));
        }
    }
}
