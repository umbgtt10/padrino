// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

#![no_std]
#![forbid(unsafe_code)]

//! **A `no_std`, zero-`unsafe`, protocol-independent credentials bookkeeper
//! that verifies, never signs, and holds no secrets. Nobody gets in without
//! someone vouching for them.**
//!
//! Padrino keeps the books on who may join a cluster and on whose word --
//! epochs, each a signer set founded or certified; the credentials newcomers
//! presented, and their answers; the members revoked -- and checks every claim
//! a protocol is asked to trust against the evidence it carries, by one
//! question: does this claim hold, given this evidence, against this epoch's
//! signers, by this rule? It names no scheme: the cryptography comes in as
//! capabilities the deployment injects, and which scheme, from which crate, is
//! the implementer's choice.
//!
//! **Six slices are built** (0.7.0): credentials, for crash-tolerant
//! protocols; quorums, for IBFT; aggregates, for HotStuff; shares, for
//! HoneyBadger BFT; an admissions bound, for a crash-tolerant protocol
//! admitting newcomers by credential; and epochs a protocol numbers as it
//! runs, with an epochs bound and a claim on the authorities' word, for IBFT's
//! keys by certificate -- conformant to version 0.7.0 of the specification in
//! the repository's `spec/`.
//!
//! # What it does
//!
//! `TrustAuthority`, `FoundEpoch`, `CertifyEpoch`, `PresentCredential`,
//! `RevokeMember`, `VerifyClaim`, `VerifyAuthorityClaim`, `CombineShares`,
//! `RecordTranscript` and
//! `CheckDecryptionShares`; the queries `ShowEpoch`, `ShowEquivocations` and
//! `ShowBooks`, the checkpoint. One entry point,
//! [`padrino::Padrino::process`], answers each with a numbered receipt and
//! tells the observer.
//!
//! * **Two roots** -- a warrant is checked against the authorities, or against an epoch's members: the epoch before, for a certification.
//! * **Evidence, whole** -- a signer outside the set, a revoked signer, a scheme not injected, a key not held, a signature that does not verify: the first fault fails it, naming the lowest at fault.
//! * **Capabilities** -- single signatures and their batches, aggregates, threshold signatures, key generations and decryption shares, each for the scheme its adapter names; a scheme's signatures checked in one batch when batches are injected for it, with the answer singles would give.
//! * **Admission, recorded** -- a credential answered and recorded, admitted or refused; it makes no one a member. Given an admissions bound, an instance keeps no more admissions than it, the oldest forgotten as the next is recorded.
//! * **Rules** -- any member, a quorum of signers, or one signer named, asked once every signature is genuine.
//! * **Shapes** -- individual signatures, an aggregate over its signers' keys, or a threshold signature under an epoch's group key, which shares are checked and combined to.
//! * **Verified claims** -- kept under a retention the deployment states: evidence seen twice verified once, and the signers behind two digests of one kind in one slot found.
//! * **Transcripts and decryption shares** -- a key generation's transcript checked and its group key held for the next epoch, whose certification takes it; members' decryption shares of a ciphertext checked, never combined.
//!
//! # Example
//!
//! ```
//! use padrino::command::Command;
//! use padrino::fresh::Fresh;
//! use padrino::instance_id::InstanceId;
//! use padrino::key::Key;
//! use padrino::member::Member;
//! use padrino::no_op_observer::NoOpObserver;
//! use padrino::origin::Origin;
//! use padrino::output::Output;
//! use padrino::padrino::Padrino;
//! use padrino::traits::single_signatures::SingleSignatures;
//! use padrino::verification::capabilities::Capabilities;
//! use padrino::verification::statement::Statement;
//! use padrino::warrants::claim::Claim;
//! use padrino::warrants::evidence::Evidence;
//! use padrino::warrants::rule::Rule;
//! use padrino::warrants::signature::Signature;
//!
//! // A stand-in for a real scheme's adapter: anyone can forge it.
//! struct StandIn;
//!
//! impl SingleSignatures for StandIn {
//!     fn scheme(&self) -> u64 {
//!         1
//!     }
//!
//!     fn verifies(&self, key: &[u8], statement: &[u8], signature: &[u8]) -> bool {
//!         signature == [key, statement].concat()
//!     }
//! }
//!
//! let mut padrino = Padrino::new(
//!     Origin::Fresh(Fresh {
//!         instance: InstanceId { node: 1, incarnation: 1 },
//!         retention: None,
//!         admissions_bound: None,
//!         ascending_epochs: false,
//!         epochs_bound: None,
//!     }),
//!     Capabilities {
//!         singles: vec![Box::new(StandIn)],
//!         batches: vec![],
//!         aggregates: vec![],
//!         thresholds: vec![],
//!         generations: vec![],
//!         decryptions: vec![],
//!     },
//!     Box::new(NoOpObserver),
//! );
//! let member = Member { id: 1, keys: vec![Key { scheme: 1, bytes: vec![0x01] }] };
//! let _ = padrino.process(Command::FoundEpoch { epoch: 1, members: vec![member], group_key: None });
//!
//! let claim = Claim { kind: 7, digest: vec![0xab; 32], slot: None };
//! let bytes = [&[0x01], Statement::claim(&claim).as_slice()].concat();
//! let evidence = Evidence::Individual { signatures: vec![Signature { signer: 1, scheme: 1, bytes }] };
//! let receipt = padrino.process(Command::VerifyClaim { epoch: 1, claim, rule: Rule::AnyMember, evidence });
//! assert_eq!(receipt.output, Output::ClaimHeld { signers: vec![1] });
//! ```

extern crate alloc;

pub mod command;
pub mod failure;
pub mod fresh;
pub mod instance_id;
pub mod key;
pub mod member;
pub mod no_op_observer;
pub mod origin;
pub mod output;
pub mod padrino;
pub mod receipt;
pub mod registry;
pub mod rejection;
pub mod rows;
pub mod traits;
pub mod verification;
pub mod warrants;

#[cfg(doctest)]
pub mod readme_doctests;
