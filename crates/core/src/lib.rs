// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

#![no_std]
#![forbid(unsafe_code)]

//! **A `no_std`, protocol-independent credentials bookkeeper.**
//!
//! Nobody gets in without someone vouching for them. `padrino` will keep the
//! books on who may join a cluster and on whose word, and check every claim a
//! protocol is asked to trust -- a server's request to join, a validator's
//! certificate, the signers behind a quorum certificate -- against the evidence
//! it carries. It verifies and never signs: the keys stay with the node, or with
//! a board's secure element.
//!
//! **Status: design.** This release holds the name and carries no API yet; the
//! first release with one is 0.2.0. The design so far is in the repository's
//! `docs/DESIGN.md`.

extern crate alloc;

pub mod admission;
pub mod backing;
pub mod certification;
pub mod checkpoint;
pub mod claim;
pub mod credential_answer;
pub mod epoch_record;
pub mod evidence;
pub mod failure;
pub mod instance_id;
pub mod key;
pub mod member;
pub mod registry;
pub mod rejection;
pub mod root;
pub mod rows;
pub mod rule;
pub mod signature;
pub mod statement;
