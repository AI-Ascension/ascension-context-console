// SPDX-License-Identifier: MIT

use super::{Snapshot, SnapshotError};
use crate::MAX_SNAPSHOT_BYTES;

const FIXTURE: &[u8] = include_bytes!("../../../../fixtures/synthetic/snapshot.json");

#[test]
fn complete_claim_requires_complete_components() {
    let source = String::from_utf8_lossy(FIXTURE);
    let changed = source
        .replace(
            "\"application_capture_complete\": false",
            "\"application_capture_complete\": true",
        )
        .replace(
            "\"incomplete_reasons\": [\"metadata_only\"]",
            "\"incomplete_reasons\": []",
        );
    assert_eq!(
        Snapshot::parse(changed.as_bytes()),
        Err(SnapshotError::Invalid("application_capture_complete"))
    );
}

#[test]
fn duplicate_keys_and_oversized_input_fail_closed() {
    assert!(Snapshot::parse(br#"{"schema":"a","schema":"b"}"#).is_err());
    let oversized = vec![b' '; MAX_SNAPSHOT_BYTES + 1];
    assert!(Snapshot::parse(&oversized).is_err());
}
