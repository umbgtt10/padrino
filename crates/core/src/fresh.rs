// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::instance_id::InstanceId;

// What a fresh instance is created with (§2): its instance id. It trusts no
// authority, holds no epoch, has recorded no admission and revoked no member,
// and its first receipt is number 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fresh {
    pub instance: InstanceId,
}
