// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::traits::aggregate_signatures::AggregateSignatures;
use crate::traits::signature_batches::SignatureBatches;
use crate::traits::single_signatures::SingleSignatures;
use crate::traits::threshold_signatures::ThresholdSignatures;

// The cryptography a deployment injects, each capability for the scheme it
// says it verifies (§4): single signatures and batches for individual
// signatures, aggregates, and threshold signatures with their shares. Of two
// of one kind for one scheme, the first is used.
pub struct Capabilities {
    pub singles: Vec<Box<dyn SingleSignatures>>,
    pub batches: Vec<Box<dyn SignatureBatches>>,
    pub aggregates: Vec<Box<dyn AggregateSignatures>>,
    pub thresholds: Vec<Box<dyn ThresholdSignatures>>,
}
