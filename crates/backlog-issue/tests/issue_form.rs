#![cfg(feature = "writable")]

use backlog_api_core::IntoRequest;
use backlog_core::id::{CustomFieldId, CustomFieldItemId, IssueId, UserId};
use backlog_issue::{AddIssueParamsBuilder, CustomFieldInput, UpdateIssueParamsBuilder};
use std::collections::HashMap;

#[test]
fn create_preserves_all_fields_in_every_form_conversion() -> backlog_api_core::Result<()> {
    let mut builder = AddIssueParamsBuilder::default();
    builder
        .project_id(1)
        .summary("test & check")
        .issue_type_id(3)
        .priority_id(2)
        .notify_user_id(vec![UserId::new(8), UserId::new(5)])
        .custom_fields(HashMap::from([
            (
                CustomFieldId::new(10),
                CustomFieldInput::Text("first".into()),
            ),
            (
                CustomFieldId::new(2),
                CustomFieldInput::MultipleList {
                    ids: vec![CustomFieldItemId::new(9), CustomFieldItemId::new(1)],
                    other_value: Some("a+b".into()),
                },
            ),
        ]));
    let original = builder.build()?;
    let params = builder
        .custom_field(
            CustomFieldId::new(10),
            CustomFieldInput::Text("last".into()),
        )
        .build()?;
    let pairs: Vec<(String, String)> = (&params).into();
    let expected = concat!(
        "projectId=1&summary=test+%26+check&issueTypeId=3&priorityId=2",
        "&notifiedUserId%5B%5D=8&notifiedUserId%5B%5D=5",
        "&customField_2=9&customField_2=1&customField_2_otherValue=a%2Bb",
        "&customField_10=last",
    );
    let request = params.to_http_request(&"https://example.com".parse()?)?;
    assert_eq!(request.body(), expected.as_bytes());
    assert_eq!(params.to_form(), pairs);
    assert_eq!(
        serde_json::to_value(IntoRequest::to_form(&params))?,
        serde_json::to_value(&pairs)?
    );
    assert_eq!(
        original.to_form().last(),
        Some(&("customField_10".into(), "first".into()))
    );
    Ok(())
}

#[test]
fn update_replaces_the_map_and_preserves_empty_other_values() -> backlog_api_core::Result<()> {
    let params = UpdateIssueParamsBuilder::default()
        .issue_id_or_key(IssueId::new(4))
        .custom_field(CustomFieldId::new(99), CustomFieldInput::Numeric(1.0))
        .custom_fields(HashMap::from([(
            CustomFieldId::new(7),
            CustomFieldInput::MultipleList {
                ids: Vec::new(),
                other_value: Some(String::new()),
            },
        )]))
        .custom_field(
            CustomFieldId::new(3),
            CustomFieldInput::CheckBox(vec![CustomFieldItemId::new(42), CustomFieldItemId::new(2)]),
        )
        .comment("edited")
        .build()?;
    let expected = vec![
        ("comment".to_owned(), "edited".to_owned()),
        ("customField_3".into(), "42".into()),
        ("customField_3".into(), "2".into()),
        ("customField_7_otherValue".into(), String::new()),
    ];
    assert_eq!(params.to_form(), expected);
    let pairs: Vec<(String, String)> = (&params).into();
    assert_eq!(pairs, expected);
    assert_eq!(
        serde_json::to_value(IntoRequest::to_form(&params))?,
        serde_json::to_value(expected)?
    );
    Ok(())
}

#[test]
fn standard_update_fields_keep_their_wire_names_and_order() -> Result<(), Box<dyn std::error::Error>>
{
    use backlog_core::{
        ApiDate, IssueKey,
        id::{AttachmentId, CategoryId, MilestoneId},
    };
    use backlog_issue::UpdateIssueParams;

    let params = UpdateIssueParams::builder()
        .issue_id_or_key("TEST-1".parse::<IssueKey>()?)
        .summary("title")
        .parent_issue_id(2)
        .description("")
        .start_date("2024-02-29".parse::<ApiDate>()?)
        .due_date("2024-03-04".parse::<ApiDate>()?)
        .estimated_hours(3.5_f32)
        .actual_hours(1_f32)
        .issue_type_id(4)
        .category_id(vec![CategoryId::new(5), CategoryId::new(6)])
        .version_id(vec![MilestoneId::new(7)])
        .milestone_id(vec![MilestoneId::new(8)])
        .priority_id(9)
        .assignee_id(10)
        .notified_user_id(vec![UserId::new(11)])
        .attachment_id(vec![AttachmentId::new(12)])
        .status_id("13")
        .resolution_id(14)
        .comment("done")
        .build()?;
    let request = params.to_http_request(&"https://example.com".parse()?)?;
    assert_eq!(request.uri().path(), "/api/v2/issues/TEST-1");
    let expected = concat!(
        "summary=title&parentIssueId=2&description=&startDate=2024-02-29&dueDate=2024-03-04",
        "&estimatedHours=3.5&actualHours=1&issueTypeId=4&categoryId%5B%5D=5&categoryId%5B%5D=6",
        "&versionId%5B%5D=7&milestoneId%5B%5D=8&priorityId=9&assigneeId=10",
        "&notifiedUserId%5B%5D=11&attachmentId%5B%5D=12&statusId=13&resolutionId=14&comment=done"
    );
    assert_eq!(std::str::from_utf8(request.body())?, expected);
    Ok(())
}
