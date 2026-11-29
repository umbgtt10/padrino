// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

//! The testing ladder's memory tier: a counting allocator, measured where the
//! allocator sees every `Layout` rather than where the books believe they
//! are, and what it measures -- a chain of epochs certified one after another
//! on one instance, with and without refusals and queries between them, and a
//! flood of claims held under a retention. Not published: it exists for its
//! tests.

pub mod allocation_counter;
pub mod chain_growth;
pub mod claim_flood;
pub mod counting_allocator;
pub mod memory_profile;
