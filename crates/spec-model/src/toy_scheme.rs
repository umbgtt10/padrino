// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

// The toy scheme the vectors are signed in (§17): a key is any bytes, and the
// signature of a statement under a key is the key's bytes followed by the
// statement's; a transcript, given its members' keys, is those keys one after
// another, then the group key's bytes, counted, then its threshold. It is no
// cryptography: anyone can forge it.
pub struct ToyScheme;

impl ToyScheme {
    // The group key and threshold a transcript yields, given the keys of the
    // members that ran it in ascending order of their ids, or none (§17): the
    // bytes between the keys and their count and the last eight, and those
    // eight, when the transcript is the one they make.
    #[must_use]
    pub fn group_key(keys: &[&[u8]], transcript: &[u8]) -> Option<(Vec<u8>, u64)> {
        let start = keys.concat().len() + 8;
        let end = transcript
            .len()
            .checked_sub(8)
            .filter(|end| *end >= start)?;
        let group_key = &transcript[start..end];
        let threshold = u64::from_be_bytes(transcript[end..].try_into().expect("eight bytes"));
        (transcript == Self::transcript(keys, group_key, threshold))
            .then(|| (group_key.to_vec(), threshold))
    }

    // The transcript of the keys given yielding a group key: the keys one after
    // another, the group key's bytes, counted, and its threshold (§17).
    #[must_use]
    pub fn transcript(keys: &[&[u8]], group_key: &[u8], threshold: u64) -> Vec<u8> {
        [
            keys.concat().as_slice(),
            &(group_key.len() as u64).to_be_bytes(),
            group_key,
            &threshold.to_be_bytes(),
        ]
        .concat()
    }

    #[must_use]
    pub fn verifies(key: &[u8], statement: &[u8], signature: &[u8]) -> bool {
        signature.len() == key.len() + statement.len()
            && signature.starts_with(key)
            && signature.ends_with(statement)
    }
}
