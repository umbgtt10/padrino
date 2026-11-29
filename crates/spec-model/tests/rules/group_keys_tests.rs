// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use padrino_spec_model::call::Call;
use padrino_spec_model::origin::Origin;
use padrino_spec_model::records::group_key::GroupKey;
use padrino_spec_model::rules::group_keys::GroupKeys;
use serde_json::json;

fn key(byte: u8) -> GroupKey {
    GroupKey {
        scheme: 1,
        bytes: vec![byte],
        threshold: 2,
    }
}

#[test]
fn effective_of_a_certification_is_its_own_key_or_the_transcript_s_for_its_epoch() {
    // Arrange
    let mut books =
        Origin::state(&json!({"Fresh": {"instance": {"node": "1", "incarnation": "1"}}}));
    books.transcripts = vec![(2, key(0x9b))];
    let bringing = json!({"CertifyEpoch": {"epoch": "2", "members": [], "group_key": {"scheme": "1", "bytes": "9c", "threshold": "2"}}});
    let bare = json!({"CertifyEpoch": {"epoch": "2", "members": []}});
    let other = json!({"CertifyEpoch": {"epoch": "3", "members": []}});

    // Act
    let keys = [&bringing, &bare, &other]
        .map(|command| GroupKeys::effective(&Call::from_value(command), &books));

    // Assert
    assert_eq!(keys, [Some(key(0x9c)), Some(key(0x9b)), None]);
}

#[test]
fn pending_of_an_epoch_is_the_key_a_transcript_holds_for_it() {
    // Arrange
    let mut books =
        Origin::state(&json!({"Fresh": {"instance": {"node": "1", "incarnation": "1"}}}));
    books.transcripts = vec![(2, key(0x9b))];

    // Act
    let pending = [2, 3].map(|epoch| GroupKeys::pending(epoch, &books).cloned());

    // Assert
    assert_eq!(pending, [Some(key(0x9b)), None]);
}
