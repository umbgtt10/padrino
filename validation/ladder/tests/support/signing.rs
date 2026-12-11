// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::matrix_words::MatrixWords;
use crate::support::spec_reader::SpecReader;
use padrino::command::Command;
use padrino::verification::statement::Statement;
use serde_json::Value;
use serde_json::json;

// A command signed over its own statement (§6) -- its warrant's evidence, or a
// claim's -- by the signers given, each a signer, a scheme and whether its
// signature is genuine; or over another statement; or given evidence of any
// shape. Decryption shares are over their ciphertext (§13).
pub struct Signing;

impl Signing {
    // A command with the evidence given, in its warrant or in its own place.
    pub fn evidenced(command: Value, evidence: Value) -> Value {
        let mut evidenced = command;
        let payload = evidenced
            .as_object_mut()
            .and_then(|object| object.values_mut().next())
            .expect("a command's payload");
        match payload.get_mut("warrant") {
            Some(warrant) => warrant["evidence"] = evidence,
            None => payload["evidence"] = evidence,
        }
        evidenced
    }

    pub fn signed(command: Value, signers: &[(u64, u64, bool)]) -> Value {
        let statement = Self::statement(&command);
        Self::signed_over(command, signers, &statement)
    }

    // A command signed over the statement given, not its own.
    pub fn signed_over(command: Value, signers: &[(u64, u64, bool)], statement: &[u8]) -> Value {
        let signatures: Vec<Value> = signers
            .iter()
            .map(|(signer, scheme, genuine)| {
                MatrixWords::signature(*signer, *scheme, *genuine, statement)
            })
            .collect();
        Self::evidenced(command, json!({"Individual": {"signatures": signatures}}))
    }

    // The statement a command's evidence or shares cover (§6).
    pub fn statement(command: &Value) -> Vec<u8> {
        match SpecReader::command(command) {
            Command::CertifyEpoch {
                epoch,
                members,
                group_key,
                ..
            } => Statement::epoch_set(epoch, &members, group_key.as_ref()),
            Command::PresentCredential {
                newcomer,
                keys,
                epoch,
                ..
            } => Statement::credential(epoch, newcomer, &keys),
            Command::VerifyClaim { claim, .. }
            | Command::VerifyAuthorityClaim { claim, .. }
            | Command::CombineShares { claim, .. } => Statement::claim(&claim),
            Command::CheckDecryptionShares { ciphertext, .. } => ciphertext,
            other => panic!("{other:?} carries no evidence"),
        }
    }
}
