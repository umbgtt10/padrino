// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::support::matrix_words::MatrixWords;
use crate::support::signing::Signing;
use proptest::collection::vec;
use proptest::prelude::Just;
use proptest::prelude::Strategy;
use proptest::prelude::any;
use proptest::prop_oneof;
use proptest::sample::select;
use proptest::sample::subsequence;
use serde_json::Value;
use serde_json::json;

// Random commands over a small world, in the specification's JSON: ids 1 to 4,
// the authority 7 and the stranger 9; epochs 0 to 4; schemes 1 and 2 injected
// and 3 not; members each holding a key in scheme 1; evidence of up to three
// signatures, each genuine over the command's own statement or forged. Each
// part leans towards a command that can take effect -- distinct members, one
// key in scheme 1, one genuine signature -- so the sequences reach every row,
// not only the rejections; one branch of the evidence is a single member's
// signature in any scheme, genuine or not, so each fault of §7 arises alone.
// Claims come in two kinds, two digests and two slots or none, under every
// rule, so equivocations arise and the query finds them.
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
            2 => (Self::epoch(), Self::ids()).prop_map(|(epoch, members)| {
                json!({"FoundEpoch": {"epoch": MatrixWords::number(epoch), "members": MatrixWords::members(&members)}})
            }),
            4 => (Self::epoch(), Self::ids(), Self::root(), Self::rule(), Self::signers()).prop_map(
                |(epoch, members, root, rule, signers)| {
                    Signing::signed(
                        json!({"CertifyEpoch": {
                            "epoch": MatrixWords::number(epoch), "members": MatrixWords::members(&members),
                            "warrant": MatrixWords::warrant_under(root, &rule),
                        }}),
                        &signers,
                    )
                }
            ),
            3 => (Self::id(), Self::schemes(), Self::epoch(), Self::root(), Self::rule(), Self::signers()).prop_map(
                |(newcomer, schemes, epoch, root, rule, signers)| {
                    Signing::signed(
                        json!({"PresentCredential": {
                            "newcomer": MatrixWords::number(newcomer), "keys": MatrixWords::keys(newcomer, &schemes),
                            "epoch": MatrixWords::number(epoch), "warrant": MatrixWords::warrant_under(root, &rule),
                        }}),
                        &signers,
                    )
                }
            ),
            2 => select(vec![1, 2, 3, 4, 9]).prop_map(|member| json!({"RevokeMember": {"member": MatrixWords::number(member)}})),
            4 => (Self::epoch(), Self::claim(), Self::rule(), Self::signers()).prop_map(|(epoch, claim, rule, signers)| {
                Signing::signed(
                    json!({"VerifyClaim": {
                        "epoch": MatrixWords::number(epoch), "claim": claim,
                        "rule": rule, "evidence": {"Individual": {"signatures": []}},
                    }}),
                    &signers,
                )
            }),
            1 => (select(vec![7, 8]), 0..3_u64).prop_map(|(kind, slot)| {
                json!({"ShowEquivocations": {"kind": MatrixWords::number(kind), "slot": MatrixWords::number(slot)}})
            }),
            1 => Self::epoch().prop_map(|epoch| json!({"ShowEpoch": {"epoch": MatrixWords::number(epoch)}})),
            1 => Just(json!({"ShowBooks": {}})),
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
