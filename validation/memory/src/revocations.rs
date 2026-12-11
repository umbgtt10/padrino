// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::command::Command;
use padrino::fresh::Fresh;
use padrino::instance_id::InstanceId;
use padrino::no_op_observer::NoOpObserver;
use padrino::origin::Origin;
use padrino::padrino::Padrino;
use padrino_toy_scheme::toy_capabilities::ToyCapabilities;

use crate::allocation_counter::AllocationCounter;

// Members revoked on a fresh instance, the counter running from the first
// revocation to the last: what the books hold of them afterwards.
pub struct Revocations<'a> {
    counter: &'a dyn AllocationCounter,
}

impl<'a> Revocations<'a> {
    pub fn new(counter: &'a dyn AllocationCounter) -> Self {
        Self { counter }
    }

    pub fn held(&self, members: &[u64]) -> isize {
        let mut padrino = Padrino::new(
            Origin::Fresh(Fresh {
                instance: InstanceId {
                    node: 1,
                    incarnation: 1,
                },
                retention: None,
                admissions_bound: None,
                ascending_epochs: false,
                epochs_bound: None,
            }),
            ToyCapabilities::singles(&[1]),
            Box::new(NoOpObserver),
        );
        self.counter.start();
        for member in members {
            let _ = padrino.process(Command::RevokeMember { member: *member });
        }
        let held = self.counter.live();
        self.counter.stop();
        held
    }
}
