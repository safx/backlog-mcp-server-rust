use backlog_core::activity::{ActivityIssue, ActivityProject};
use backlog_core::id::{IssueId, ProjectId};
use serde_json::json;

#[test]
fn activity_ids_must_fit_in_u32() {
    for input in [
        json!({}),
        json!({"id": -1}),
        json!({"id": "1"}),
        json!({"id": 4294967296_u64}),
    ] {
        assert_eq!(
            ActivityProject::from_json_value(&input),
            None,
            "project {input}"
        );
        assert_eq!(
            ActivityIssue::from_json_value(&input),
            None,
            "issue {input}"
        );
    }
}

#[test]
fn partial_activity_payloads_retain_their_ids() {
    let input = json!({"id": u32::MAX});
    let project = ActivityProject::from_json_value(&input).expect("project ID fits in u32");
    assert_eq!(project.id, ProjectId::new(u32::MAX));
    assert_eq!(project.project_key, "");
    assert_eq!(project.name, "");
    assert_eq!(project.archived, None);

    let issue = ActivityIssue::from_json_value(&input).expect("issue ID fits in u32");
    assert_eq!(issue.id, IssueId::new(u32::MAX));
    assert_eq!(issue.key_id, 0);
    assert_eq!(issue.summary, "");
    assert_eq!(issue.description, None);
}

#[test]
fn activity_content_preserves_the_snake_case_issue_number() -> serde_json::Result<()> {
    let content = json!({"id": 300, "key_id": 400, "summary": "Issue Updated"});
    let issue = ActivityIssue::from_json_value(&content).expect("activity content includes an ID");
    assert_eq!(issue.key_id, 400);
    assert_eq!(serde_json::from_value::<ActivityIssue>(content)?, issue);
    assert_eq!(serde_json::to_value(&issue)?["keyId"], 400);
    Ok(())
}
