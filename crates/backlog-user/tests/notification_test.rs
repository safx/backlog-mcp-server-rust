use backlog_core::identifier::NotificationId;
use backlog_user::models::Notification;

#[test]
fn test_deserialize_minimal_notification() -> serde_json::Result<()> {
    let json = r#"{
        "id": 22,
        "alreadyRead": false,
        "reason": 2,
        "resourceAlreadyRead": false,
        "project": {
            "id": 92,
            "projectKey": "SUB",
            "name": "Subtasking",
            "chartEnabled": false,
            "subtaskingEnabled": true,
            "projectLeaderCanEditProjectLeader": false,
            "useWiki": true,
            "useFileSharing": true,
            "useWikiTreeView": true,
            "useOriginalImageSizeAtWiki": false,
            "textFormattingRule": "markdown",
            "archived": false,
            "displayOrder": 0,
            "useDevAttributes": true
        },
        "issue": null,
        "comment": null,
        "pullRequest": null,
        "pullRequestComment": null,
        "sender": {
            "id": 2,
            "userId": "user1",
            "name": "Test User",
            "roleType": 2,
            "lang": "en",
            "mailAddress": "user@example.com"
        },
        "created": "2024-12-01T10:00:00Z"
    }"#;

    let notification: Notification = serde_json::from_str(json)?;
    assert_eq!(notification.id, NotificationId::from(22));
    assert!(!notification.already_read);
    assert!(!notification.resource_already_read);
    assert!(notification.issue.is_none());
    assert!(notification.comment.is_none());
    assert!(notification.pull_request.is_none());
    assert!(notification.pull_request_comment.is_none());
    Ok(())
}

#[cfg(feature = "writable")]
#[test]
fn notification_writes_send_empty_forms() -> backlog_api_core::Result<()> {
    use backlog_api_core::IntoRequest;
    use backlog_user::{MarkNotificationAsReadParams, ResetUnreadNotificationCountParams};

    fn check_post(params: impl IntoRequest, path: &str) -> backlog_api_core::Result<()> {
        assert_eq!(
            serde_json::to_value(params.to_form())?,
            serde_json::json!([])
        );
        let request = params.to_http_request(&"https://example.com".parse()?)?;
        assert_eq!(request.method(), "POST");
        assert_eq!(request.uri().path(), path);
        assert_eq!(request.uri().query(), None);
        assert_eq!(
            request.headers()["content-type"],
            "application/x-www-form-urlencoded"
        );
        assert!(request.body().is_empty());
        Ok(())
    }

    check_post(
        MarkNotificationAsReadParams::new(789u32),
        "/api/v2/notifications/789/markAsRead",
    )?;
    check_post(
        ResetUnreadNotificationCountParams::new(),
        "/api/v2/notifications/markAsRead",
    )
}
