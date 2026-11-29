// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::matrix_words::MatrixWords;
use crate::support::signing::Signing;
use serde_json::Value;
use serde_json::json;

// A piece of evidence as the signers who sign it: each a signer, a scheme and
// whether its signature is genuine.
pub type Signers = Vec<(u64, u64, bool)>;

// The situations the exhaustive matrix asks every command in, each named and
// set up by the commands that lead to it -- authority 7 holding a key in
// scheme 1, epoch 1 founded with members 1 and 2, each holding one -- and the
// evidence of every kind the rows tell apart.
pub struct Situations;

impl Situations {
    pub fn all() -> Vec<(&'static str, Vec<Value>)> {
        let trust =
            json!({"TrustAuthority": {"authority": "7", "keys": MatrixWords::keys(7, &[1])}});
        let found = json!({"FoundEpoch": {"epoch": "1", "members": MatrixWords::members(&[1, 2])}});
        let revoke = json!({"RevokeMember": {"member": "2"}});
        let certify = Signing::signed(
            json!({"CertifyEpoch": {
                "epoch": "2", "members": MatrixWords::members(&[1, 2, 3]), "warrant": MatrixWords::warrant("Chain"),
            }}),
            &[(1, 1, true)],
        );
        let present = Signing::signed(
            json!({"PresentCredential": {
                "newcomer": "4", "keys": MatrixWords::keys(4, &[1]), "epoch": "1", "warrant": MatrixWords::warrant("Chain"),
            }}),
            &[(1, 1, true)],
        );
        let top = json!({"FoundEpoch": {"epoch": MatrixWords::number(u64::MAX), "members": MatrixWords::members(&[1])}});
        let in_slot_9 = |digest: &str| {
            Signing::signed(
                json!({"VerifyClaim": {
                    "epoch": "1", "claim": {"kind": "7", "digest": digest, "slot": "9"},
                    "rule": {"AnyMember": {}}, "evidence": {"Individual": {"signatures": []}},
                }}),
                &[(1, 1, true)],
            )
        };
        vec![
            ("fresh", vec![]),
            ("an authority trusted", vec![trust.clone()]),
            ("a member revoked, nothing founded", vec![revoke.clone()]),
            ("an epoch founded", vec![found.clone()]),
            (
                "an authority and an epoch",
                vec![trust.clone(), found.clone()],
            ),
            (
                "a member of the epoch revoked",
                vec![trust.clone(), found.clone(), revoke],
            ),
            ("two epochs", vec![trust.clone(), found.clone(), certify]),
            ("a credential recorded", vec![trust, found.clone(), present]),
            ("the top epoch", vec![top]),
            (
                "an equivocation kept",
                vec![found, in_slot_9("aa"), in_slot_9("bb")],
            ),
        ]
    }

    // As (signer, scheme, genuine): none; a member's; two members'; a signer
    // repeated; an unknown signer; the member some situations revoke; a scheme
    // not injected; a scheme no member holds a key in; a forgery; the
    // authority's; the member only epoch 2 holds.
    // The rules beside any member, each with the evidence that tells it apart:
    // one member's signature, and two members'.
    pub fn ruled() -> Vec<(Value, Signers)> {
        let rules = [
            json!({"AtLeast": {"signers": "2"}}),
            json!({"Named": {"signer": "2"}}),
            json!({"Named": {"signer": "3"}}),
        ];
        let evidence = [vec![(1, 1, true)], vec![(2, 1, true), (1, 1, true)]];
        rules
            .iter()
            .flat_map(|rule| {
                evidence
                    .iter()
                    .map(move |signers| (rule.clone(), signers.clone()))
            })
            .collect()
    }

    pub fn evidence() -> Vec<Signers> {
        vec![
            vec![],
            vec![(1, 1, true)],
            vec![(2, 1, true), (1, 1, true)],
            vec![(1, 1, true), (1, 1, true)],
            vec![(9, 1, true)],
            vec![(2, 1, true)],
            vec![(1, 3, true)],
            vec![(1, 2, true)],
            vec![(1, 1, false)],
            vec![(7, 1, true)],
            vec![(3, 1, true)],
        ]
    }
}
