// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::matrix_words::MatrixWords;
use crate::support::signing::Signing;
use crate::support::situations::Signers;
use crate::support::situations::Situations;
use proptest::collection::vec;
use proptest::prelude::Just;
use proptest::prelude::Strategy;
use proptest::prelude::any;
use proptest::prop_oneof;
use proptest::sample::select;
use proptest::sample::subsequence;
use serde_json::Value;
use serde_json::json;

// The evidence a command is given: individual signatures by the signers
// listed, or the shape Situations offers at the place given.
#[derive(Debug, Clone)]
enum Evidenced {
    Signed(Signers),
    Shaped(usize),
}

// Random commands over a small world, in the specification's JSON: ids 1 to 4,
// the authority 7 and the stranger 9; epochs 0 to 4; schemes 1 and 2 injected
// and 3 not; members each holding a key in scheme 1; evidence of up to three
// signatures, each genuine over the command's own statement or forged. Each
// part leans towards a command that can take effect -- distinct members, one
// key in scheme 1, one genuine signature -- so the sequences reach every row,
// not only the rejections; one branch of the evidence is a single member's
// signature in any scheme, genuine or not, so each fault of §7 arises alone.
// Claims come in two kinds, two digests and two slots or none, under every
// rule, so equivocations arise and the query finds them. One founding in two
// is epoch 1 of all four members with a group key in scheme 1, decryption
// shares lean towards epochs 1 and 2, and transcripts towards it -- epoch 2,
// genuine, in scheme 1, for all four -- so they are recorded and recorded
// again; the group key one yields, of byte 9b, is none a certification brings,
// so any it brings contests it, and one certification in three brings none for
// epoch 2, signed by member 1 under the chain as though it took that key. Four
// credentials in seven are the stranger 9's, in epoch 1 under the chain, on a
// member's signature genuine or forged, so credentials are recorded, forgeries
// among them, past the admissions bound. Now and then a claim is asked on the
// authorities' word, signed as any other evidence, so authority 7, when
// trusted, vouches for it.
pub struct RandomCommands;

impl RandomCommands {
    pub fn sequence() -> impl Strategy<Value = Vec<Value>> {
        vec(Self::command(), 0..24)
    }

    fn command() -> impl Strategy<Value = Value> {
        prop_oneof![
            2 => (Self::id(), Self::schemes()).prop_map(|(authority, schemes)| {
                json!({"TrustAuthority": {
                    "authority": MatrixWords::number(authority), "keys": MatrixWords::keys(authority, &schemes),
                }})
            }),
            2 => Just(json!({"FoundEpoch": {
                "epoch": "1", "members": MatrixWords::members(&[1, 2, 3, 4]), "group_key": MatrixWords::group_key(1),
            }})),
            2 => (Self::epoch(), Self::ids(), Self::group_key()).prop_map(|(epoch, members, group_key)| {
                let mut founding = json!({"FoundEpoch": {"epoch": MatrixWords::number(epoch), "members": MatrixWords::members(&members)}});
                if let Some(key) = group_key {
                    founding["FoundEpoch"]["group_key"] = key;
                }
                founding
            }),
            4 => (Self::epoch(), Self::ids(), Self::group_key(), Self::root(), Self::rule(), Self::evidence()).prop_map(
                |(epoch, members, group_key, root, rule, evidence)| {
                    let mut certification = json!({"CertifyEpoch": {
                        "epoch": MatrixWords::number(epoch), "members": MatrixWords::members(&members),
                        "warrant": MatrixWords::warrant_under(root, &rule),
                    }});
                    if let Some(key) = group_key {
                        certification["CertifyEpoch"]["group_key"] = key;
                    }
                    Self::evidenced(certification, evidence)
                }
            ),
            2 => Self::ids().prop_map(|members| {
                let template = json!({"CertifyEpoch": {
                    "epoch": "2", "members": MatrixWords::members(&members), "group_key": Self::transcripts_key(),
                    "warrant": MatrixWords::warrant("Chain"),
                }});
                let statement = Signing::statement(&template);
                let mut certification = Signing::signed_over(template, &[(1, 1, true)], &statement);
                certification["CertifyEpoch"].as_object_mut().expect("a payload").remove("group_key");
                certification
            }),
            3 => (select(vec![2, 2, 2, 2, 0, 1, 3, 4]), select(vec![1, 1, 1, 1, 2, 3]), Self::ran(), select(vec![true, true, true, true, false])).prop_map(
                |(epoch, scheme, members, genuine)| {
                    let transcript = if genuine { MatrixWords::transcript(&members, scheme, 0x9b) } else { json!("") };
                    json!({"RecordTranscript": {
                        "epoch": MatrixWords::number(epoch), "scheme": MatrixWords::number(scheme), "transcript": transcript,
                    }})
                }
            ),
            2 => (select(vec![1, 1, 2, 0, 3, 4]), Self::shares()).prop_map(|(epoch, shares)| {
                let ciphertext = [0xc1];
                let shares: Vec<Value> = shares
                    .iter()
                    .map(|(signer, genuine)| MatrixWords::share(*signer, 1, *genuine, &ciphertext))
                    .collect();
                json!({"CheckDecryptionShares": {
                    "epoch": MatrixWords::number(epoch), "ciphertext": MatrixWords::bytes(&ciphertext), "shares": shares,
                }})
            }),
            3 => (Self::id(), Self::schemes(), Self::epoch(), Self::root(), Self::rule(), Self::evidence()).prop_map(
                |(newcomer, schemes, epoch, root, rule, evidence)| {
                    Self::evidenced(
                        json!({"PresentCredential": {
                            "newcomer": MatrixWords::number(newcomer), "keys": MatrixWords::keys(newcomer, &schemes),
                            "epoch": MatrixWords::number(epoch), "warrant": MatrixWords::warrant_under(root, &rule),
                        }}),
                        evidence,
                    )
                }
            ),
            4 => (select(vec![1, 2, 3, 4]), any::<bool>()).prop_map(|(sponsor, genuine)| {
                Signing::signed(
                    json!({"PresentCredential": {
                        "newcomer": "9", "keys": MatrixWords::keys(9, &[1]), "epoch": "1",
                        "warrant": MatrixWords::warrant("Chain"),
                    }}),
                    &[(sponsor, 1, genuine)],
                )
            }),
            2 => select(vec![1, 2, 3, 4, 9]).prop_map(|member| json!({"RevokeMember": {"member": MatrixWords::number(member)}})),
            4 => (Self::epoch(), Self::claim(), Self::rule(), Self::evidence()).prop_map(|(epoch, claim, rule, evidence)| {
                Self::evidenced(
                    json!({"VerifyClaim": {
                        "epoch": MatrixWords::number(epoch), "claim": claim,
                        "rule": rule, "evidence": {"Individual": {"signatures": []}},
                    }}),
                    evidence,
                )
            }),
            1 => (Self::claim(), Self::rule(), Self::evidence()).prop_map(|(claim, rule, evidence)| {
                Self::evidenced(
                    json!({"VerifyAuthorityClaim": {
                        "claim": claim, "rule": rule, "evidence": {"Individual": {"signatures": []}},
                    }}),
                    evidence,
                )
            }),
            2 => (Self::epoch(), Self::claim(), Self::shares()).prop_map(
                |(epoch, claim, shares)| {
                    let template = json!({"CombineShares": {"epoch": MatrixWords::number(epoch), "claim": claim, "shares": []}});
                    let statement = Signing::statement(&template);
                    let mut combination = template;
                    combination["CombineShares"]["shares"] = shares
                        .iter()
                        .map(|(signer, genuine)| MatrixWords::share(*signer, 1, *genuine, &statement))
                        .collect();
                    combination
                }
            ),
            1 => (select(vec![7, 8]), 0..3_u64).prop_map(|(kind, slot)| {
                json!({"ShowEquivocations": {"kind": MatrixWords::number(kind), "slot": MatrixWords::number(slot)}})
            }),
            1 => Self::epoch().prop_map(|epoch| json!({"ShowEpoch": {"epoch": MatrixWords::number(epoch)}})),
            1 => Just(json!({"ShowBooks": {}})),
        ]
    }

    // Evidence mostly of individual signatures, now and then of another shape:
    // an aggregate or a threshold signature, genuine or not, as Situations
    // offers them.
    fn evidence() -> impl Strategy<Value = Evidenced> {
        prop_oneof![
            4 => Self::signers().prop_map(Evidenced::Signed),
            2 => (0..10_usize).prop_map(Evidenced::Shaped),
        ]
    }

    fn evidenced(template: Value, evidence: Evidenced) -> Value {
        match evidence {
            Evidenced::Signed(signers) => Signing::signed(template, &signers),
            Evidenced::Shaped(shape) => {
                let statement = Signing::statement(&template);
                let shaped = Situations::shaped(&statement).swap_remove(shape);
                Signing::evidenced(template, shaped)
            }
        }
    }

    // Shares mostly from distinct members, each genuine; else any signers,
    // genuine or not.
    fn shares() -> impl Strategy<Value = Vec<(u64, bool)>> {
        prop_oneof![
            3 => subsequence(vec![1, 2, 3, 4], 1..=3).prop_map(|signers| signers.into_iter().map(|signer| (signer, true)).collect()),
            1 => vec((select(vec![1, 2, 3, 4, 9]), any::<bool>()), 0..4),
        ]
    }

    // Mostly none; else bytes 9a and threshold 2, in scheme 1, 2 or 3.
    fn group_key() -> impl Strategy<Value = Option<Value>> {
        prop_oneof![
            2 => Just(None),
            2 => Just(Some(MatrixWords::group_key(1))),
            1 => select(vec![2, 3]).prop_map(|scheme| Some(MatrixWords::group_key(scheme))),
        ]
    }

    // A claim of kind 7 or 8, of one of two digests, in slot 1 or 2 or none.
    fn claim() -> impl Strategy<Value = Value> {
        (
            select(vec![7, 8]),
            select(vec!["aa", "bb"]),
            select(vec![None, Some(1), Some(2)]),
        )
            .prop_map(|(kind, digest, slot)| {
                let mut claim = json!({"kind": MatrixWords::number(kind), "digest": digest});
                if let Some(slot) = slot {
                    claim["slot"] = MatrixWords::number(slot);
                }
                claim
            })
    }

    fn epoch() -> impl Strategy<Value = u64> {
        0..5_u64
    }

    fn id() -> impl Strategy<Value = u64> {
        select(vec![1, 2, 3, 4, 7, 9])
    }

    fn ids() -> impl Strategy<Value = Vec<u64>> {
        prop_oneof![
            4 => subsequence(vec![1, 2, 3, 4], 1..=4),
            1 => vec(select(vec![1, 2, 3, 4]), 0..4),
        ]
    }

    // The members a key generation ran among: mostly all four, as the leaning
    // founding names them; else any of them.
    fn ran() -> impl Strategy<Value = Vec<u64>> {
        prop_oneof![
            3 => Just(vec![1, 2, 3, 4]),
            1 => subsequence(vec![1, 2, 3, 4], 1..=4),
        ]
    }

    // The group key a genuine transcript in scheme 1 yields: bytes 9b,
    // threshold 2.
    fn transcripts_key() -> Value {
        json!({"scheme": "1", "bytes": "9b", "threshold": "2"})
    }

    fn root() -> impl Strategy<Value = &'static str> {
        select(vec!["Authority", "Chain"])
    }

    // Mostly any member; a quorum of 1 to 3; a member named.
    fn rule() -> impl Strategy<Value = Value> {
        prop_oneof![
            3 => Just(json!({"AnyMember": {}})),
            1 => (1..4_u64).prop_map(|signers| json!({"AtLeast": {"signers": MatrixWords::number(signers)}})),
            1 => select(vec![1, 2, 3, 4]).prop_map(|signer| json!({"Named": {"signer": MatrixWords::number(signer)}})),
        ]
    }

    fn schemes() -> impl Strategy<Value = Vec<u64>> {
        prop_oneof![
            3 => Just(vec![1]),
            1 => vec(select(vec![1, 2]), 0..3),
        ]
    }

    fn signers() -> impl Strategy<Value = Vec<(u64, u64, bool)>> {
        prop_oneof![
            4 => select(vec![1, 2, 3, 4, 7]).prop_map(|signer| vec![(signer, 1, true)]),
            3 => (select(vec![1, 2, 3, 4]), select(vec![1, 2, 3]), any::<bool>())
                .prop_map(|signature| vec![signature]),
            2 => vec((Self::id(), select(vec![1, 1, 1, 2, 3]), any::<bool>()), 0..4),
        ]
    }
}
