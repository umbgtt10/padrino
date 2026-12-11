// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::matrix_words::MatrixWords;
use crate::support::signing::Signing;
use serde_json::Value;
use serde_json::json;

// A piece of evidence as the signers who sign it: each a signer, a scheme and
// whether its signature is genuine.
pub type Signers = Vec<(u64, u64, bool)>;

// The situations the exhaustive matrix asks every command in, each named,
// created from its origin -- keeping up to three verified claims, in two of
// them bounding the admissions, at 1 and at 0, in three letting the epochs
// ascend, and in one bounding them at 1 -- and set up by the commands
// that lead to it -- authority 7 holding a key in scheme 1, epoch 1 founded
// with members 1 and 2, each holding one, and a transcript of theirs yielding
// epoch 2's group key -- and the evidence of every kind the rows tell apart.
pub struct Situations;

impl Situations {
    pub fn all() -> Vec<(&'static str, Value, Vec<Value>)> {
        let kept = Self::origin(None);
        let bounded = |bound: u64| Self::origin(Some(bound));
        let ascending = Self::with(Self::origin(None), "ascending_epochs", json!(true));
        let epochs_bounded = Self::with(Self::origin(None), "epochs_bound", json!("1"));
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
        let certify_again = certify.clone();
        let present = Signing::signed(
            json!({"PresentCredential": {
                "newcomer": "4", "keys": MatrixWords::keys(4, &[1]), "epoch": "1", "warrant": MatrixWords::warrant("Chain"),
            }}),
            &[(1, 1, true)],
        );
        let top = json!({"FoundEpoch": {"epoch": MatrixWords::number(u64::MAX), "members": MatrixWords::members(&[1])}});
        let keyed = |scheme: u64| {
            json!({"FoundEpoch": {
                "epoch": "1", "members": MatrixWords::members(&[1, 2]), "group_key": MatrixWords::group_key(scheme),
            }})
        };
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
            ("fresh", kept.clone(), vec![]),
            ("an authority trusted", kept.clone(), vec![trust.clone()]),
            (
                "a member revoked, nothing founded",
                kept.clone(),
                vec![revoke.clone()],
            ),
            ("an epoch founded", kept.clone(), vec![found.clone()]),
            (
                "an authority and an epoch",
                kept.clone(),
                vec![trust.clone(), found.clone()],
            ),
            (
                "a member of the epoch revoked",
                kept.clone(),
                vec![trust.clone(), found.clone(), revoke],
            ),
            (
                "two epochs",
                kept.clone(),
                vec![trust.clone(), found.clone(), certify],
            ),
            (
                "a credential recorded",
                kept.clone(),
                vec![trust.clone(), found.clone(), present.clone()],
            ),
            ("the top epoch", kept.clone(), vec![top]),
            (
                "an equivocation kept",
                kept.clone(),
                vec![found.clone(), in_slot_9("aa"), in_slot_9("bb")],
            ),
            ("a group key held", kept.clone(), vec![keyed(1)]),
            (
                "a group key held, a member revoked",
                kept.clone(),
                vec![keyed(1), json!({"RevokeMember": {"member": "2"}})],
            ),
            (
                "a group key in a scheme its members hold no key in",
                kept.clone(),
                vec![keyed(2)],
            ),
            (
                "a group key in a scheme not injected",
                kept.clone(),
                vec![keyed(3)],
            ),
            (
                "a transcript recorded",
                kept,
                vec![
                    found.clone(),
                    json!({"RecordTranscript": {"epoch": "2", "scheme": "1", "transcript": MatrixWords::transcript(&[1, 2], 1, 0x9a)}}),
                ],
            ),
            (
                "a credential recorded, the admissions bound at 1",
                bounded(1),
                vec![trust.clone(), found.clone(), present],
            ),
            (
                "an epoch founded, the admissions bound at 0",
                bounded(0),
                vec![trust.clone(), found.clone()],
            ),
            (
                "an epoch founded, the epochs ascending",
                ascending.clone(),
                vec![trust.clone(), found.clone()],
            ),
            (
                "the top epoch, the epochs ascending",
                ascending.clone(),
                vec![
                    json!({"FoundEpoch": {"epoch": MatrixWords::number(u64::MAX), "members": MatrixWords::members(&[1])}}),
                ],
            ),
            (
                "a transcript recorded past a gap, the epochs ascending",
                ascending,
                vec![
                    found.clone(),
                    json!({"RecordTranscript": {"epoch": "3", "scheme": "1", "transcript": MatrixWords::transcript(&[1, 2], 1, 0x9a)}}),
                ],
            ),
            (
                "two epochs, the epochs bound at 1",
                epochs_bounded,
                vec![trust, found, certify_again],
            ),
        ]
    }

    // An origin given one more of its fields (§2).
    fn with(origin: Value, field: &str, value: Value) -> Value {
        let mut origin = origin;
        origin["Fresh"][field] = value;
        origin
    }

    // The origin of every situation: instance 1's first incarnation, keeping
    // up to three verified claims, and its admissions bounded as given.
    pub fn origin(admissions_bound: Option<u64>) -> Value {
        let mut origin =
            json!({"Fresh": {"instance": {"node": "1", "incarnation": "1"}, "retention": "3"}});
        if let Some(bound) = admissions_bound {
            origin["Fresh"]["admissions_bound"] = MatrixWords::number(bound);
        }
        origin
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

    // Evidence of the other shapes, over the statement given: an aggregate of
    // members 1 and 2, forged, of a stranger, of the member some situations
    // revoke, in a scheme not injected and in one no member holds a key in,
    // of no signer and of a signer twice; a threshold signature, and forged.
    pub fn shaped(statement: &[u8]) -> Vec<Value> {
        vec![
            MatrixWords::aggregate(1, &[2, 1], true, statement),
            MatrixWords::aggregate(1, &[1, 2], false, statement),
            MatrixWords::aggregate(1, &[1, 9], true, statement),
            MatrixWords::aggregate(1, &[2], true, statement),
            MatrixWords::aggregate(3, &[1], true, statement),
            MatrixWords::aggregate(2, &[1], true, statement),
            MatrixWords::aggregate(1, &[], true, statement),
            MatrixWords::aggregate(1, &[1, 1], true, statement),
            MatrixWords::threshold(true, statement),
            MatrixWords::threshold(false, statement),
        ]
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
