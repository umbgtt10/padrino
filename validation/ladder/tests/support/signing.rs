// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::matrix_words::MatrixWords;
use crate::support::spec_reader::SpecReader;
use padrino::command::Command;
use padrino::verification::statement::Statement;
use serde_json::Value;

// A command signed over its own statement (§6) -- its warrant's evidence, or a
// claim's -- by the signers given, each a signer, a scheme and whether its
// signature is genuine.
pub struct Signing;

impl Signing {
    pub fn signed(command: Value, signers: &[(u64, u64, bool)]) -> Value {
        let statement = match SpecReader::command(&command) {
            Command::CertifyEpoch { epoch, members, .. } => Statement::epoch_set(epoch, &members),
            Command::PresentCredential {
                newcomer,
                keys,
                epoch,
                ..
            } => Statement::credential(epoch, newcomer, &keys),
            Command::VerifyClaim { claim, .. } => Statement::claim(&claim),
            other => panic!("{other:?} carries no evidence"),
        };
        let signatures: Vec<Value> = signers
            .iter()
            .map(|(signer, scheme, genuine)| {
                MatrixWords::signature(*signer, *scheme, *genuine, &statement)
            })
            .collect();
        let mut signed = command;
        let payload = signed
            .as_object_mut()
            .and_then(|object| object.values_mut().next())
            .expect("a command's payload");
        let evidence = match payload.get_mut("warrant") {
            Some(warrant) => &mut warrant["evidence"],
            None => &mut payload["evidence"],
        };
        evidence["Individual"]["signatures"] = Value::Array(signatures);
        signed
    }
}
