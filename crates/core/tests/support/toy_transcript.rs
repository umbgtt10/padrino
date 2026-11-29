// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// The toy scheme's transcript (§17): the members' keys one after another, in
// ascending order of their ids, then the group key's bytes, counted, then its
// threshold.
pub struct ToyTranscript;

impl ToyTranscript {
    pub fn of(keys: &[&[u8]], group_key: &[u8], threshold: u64) -> Vec<u8> {
        let counted = u64::try_from(group_key.len()).expect("a short key");
        [
            keys.concat().as_slice(),
            &counted.to_be_bytes(),
            group_key,
            &threshold.to_be_bytes(),
        ]
        .concat()
    }
}
