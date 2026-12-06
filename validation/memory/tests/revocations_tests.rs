// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The memory tier, members revoked: the books hold each as eight bytes in a
// list, ascending, and nothing more.

use crate::support::installed::ALLOCATOR;
use padrino_memory::revocations::Revocations;
use std::mem::size_of;

#[test]
fn held_of_members_revoked_is_eight_bytes_each() {
    // Arrange
    let revocations = Revocations::new(&ALLOCATOR);

    // Act
    let held = revocations.held(&[9, 3, 7]);

    // Assert
    assert_eq!(held, (3 * size_of::<u64>()) as isize);
}
