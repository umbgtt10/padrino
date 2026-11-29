// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::traits::signature_batches::SignatureBatches;
use crate::traits::single_signatures::SingleSignatures;

// The cryptography a deployment injects, each capability for the scheme it
// says it verifies (§4). A scheme is injected when a capability of either kind
// is; of two of one kind for one scheme, the first is used.
pub struct Capabilities {
    pub singles: Vec<Box<dyn SingleSignatures>>,
    pub batches: Vec<Box<dyn SignatureBatches>>,
}
