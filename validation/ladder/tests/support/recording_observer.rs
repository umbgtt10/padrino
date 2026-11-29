// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::command::Command;
use padrino::receipt::Receipt;
use padrino::traits::observer::Observer;
use std::cell::RefCell;
use std::rc::Rc;

// The calls an observer was told of, each with its receipt, shared with the
// test that reads them.
pub type Calls = Rc<RefCell<Vec<(Command, Receipt)>>>;

// An observer keeping every call it is told of, in a list its test holds too.
pub struct RecordingObserver {
    calls: Calls,
}

impl RecordingObserver {
    pub fn new(calls: Calls) -> Self {
        Self { calls }
    }
}

impl Observer for RecordingObserver {
    fn observe(&mut self, command: &Command, receipt: &Receipt) {
        self.calls
            .borrow_mut()
            .push((command.clone(), receipt.clone()));
    }
}
