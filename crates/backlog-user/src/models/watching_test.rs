use super::{Watching, WatchingCount, WatchingType};
use crate::{GetWatchingCountResponse, GetWatchingListResponse};
use backlog_core::identifier::WatchingId;

#[test]
fn test_deserialize_minimal_watching() -> serde_json::Result<()> {
    let json = r#"{
        "id": 123,
        "resourceAlreadyRead": false,
        "type": "issue",
        "created": "2023-01-01T00:00:00Z",
        "updated": "2023-01-01T00:00:00Z"
    }"#;

    let watching: Watching = serde_json::from_str(json)?;
    assert_eq!(watching.id, WatchingId::from(123));
    assert!(!watching.resource_already_read);
    assert_eq!(watching.watching_type, WatchingType::Issue);
    assert!(watching.note.is_none());
    assert!(watching.issue.is_none());
    assert!(watching.last_content_updated.is_none());
    Ok(())
}

#[test]
fn test_deserialize_watching_with_note() -> serde_json::Result<()> {
    let json = r#"{
        "id": 456,
        "resourceAlreadyRead": true,
        "note": "Important issue to track",
        "type": "issue",
        "lastContentUpdated": "2023-01-02T12:00:00Z",
        "created": "2023-01-01T00:00:00Z",
        "updated": "2023-01-02T00:00:00Z"
    }"#;

    let watching: Watching = serde_json::from_str(json)?;
    assert_eq!(watching.id, WatchingId::from(456));
    assert!(watching.resource_already_read);
    assert_eq!(watching.note.as_deref(), Some("Important issue to track"));
    assert!(watching.last_content_updated.is_some());
    Ok(())
}

#[test]
fn test_watching_type_serialization() -> serde_json::Result<()> {
    let kind = WatchingType::Issue;
    assert_eq!(serde_json::to_string(&kind)?, r#""issue""#);
    assert_eq!(serde_json::from_str::<WatchingType>(r#""issue""#)?, kind);
    Ok(())
}

#[test]
fn test_deserialize_watching_list() -> serde_json::Result<()> {
    let json = r#"[
        {
            "id": 1,
            "type": "issue",
            "created": "2023-01-01T00:00:00Z",
            "updated": "2023-01-01T00:00:00Z"
        },
        {
            "id": 2,
            "note": null,
            "alreadyRead": true,
            "resourceAlreadyRead": true,
            "type": "issue",
            "created": "2023-01-02T00:00:00Z",
            "updated": "2023-01-02T00:00:00Z"
        }
    ]"#;

    let watchings: GetWatchingListResponse = serde_json::from_str(json)?;
    assert_eq!(watchings.len(), 2);
    assert_eq!(watchings[0].id, WatchingId::from(1));
    assert!(!watchings[0].already_read);
    assert!(!watchings[0].resource_already_read);
    assert_eq!(watchings[1].id, WatchingId::from(2));
    assert!(watchings[1].already_read);
    assert!(watchings[1].resource_already_read);
    assert!(watchings[1].note.is_none());
    Ok(())
}

#[test]
fn test_watching_count_deserialization() -> serde_json::Result<()> {
    let json = r#"{"count": 138}"#;
    let watching_count: GetWatchingCountResponse = serde_json::from_str(json)?;
    assert_eq!(watching_count, WatchingCount { count: 138 });
    Ok(())
}

#[test]
fn test_watching_count_zero() -> serde_json::Result<()> {
    let json = r#"{"count": 0}"#;
    let watching_count: GetWatchingCountResponse = serde_json::from_str(json)?;
    assert_eq!(watching_count, WatchingCount { count: 0 });
    Ok(())
}
