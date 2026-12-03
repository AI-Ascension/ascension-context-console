// SPDX-License-Identifier: MIT

use context_reader::{CaptureMode, ComponentStatus, SnapshotError, parse_snapshot};

#[test]
fn synthetic_fixture_projects_metadata_and_mappings() -> Result<(), SnapshotError> {
    let bytes = include_bytes!("../../../fixtures/synthetic/snapshot.json");
    let snapshot = parse_snapshot(bytes)?;
    let projection = snapshot.projection();
    assert_eq!(projection.boundary, "adapter.http_body");
    assert_eq!(projection.capture_mode, CaptureMode::Metadata);
    assert!(!projection.application_capture_complete);
    assert_eq!(projection.component_count, 1);
    assert_eq!(snapshot.components().len(), 1);
    let component = &snapshot.components()[0];
    assert_eq!(component.content_status, ComponentStatus::MetadataOnly);
    assert!(component.content_ref.is_none() && component.sha256.is_none());
    assert_eq!(snapshot.mapping()[0].component_ids, ["component-t02-body"]);
    assert_eq!(snapshot.mapping()[1].transformation, "omitted");
    assert!(snapshot.mapping()[1].component_ids.is_empty());
    Ok(())
}
