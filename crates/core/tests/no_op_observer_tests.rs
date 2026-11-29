// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino::command::Command;
use padrino::no_op_observer::NoOpObserver;
use padrino::output::Output;
use padrino::receipt::Receipt;
use padrino::traits::observer::Observer;

#[test]
fn observe_of_any_call_does_nothing() {
    // Arrange
    let mut observer = NoOpObserver;
    let receipt = Receipt {
        number: 1,
        output: Output::MemberRevoked,
    };

    // Act & Assert
    observer.observe(&Command::RevokeMember { member: 3 }, &receipt);
}
