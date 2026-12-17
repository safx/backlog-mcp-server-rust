use backlog_issue::Issue;

#[test]
fn issue_deserialization() -> serde_json::Result<()> {
    let issue: Issue = serde_json::from_str(include_str!("fixtures/issue.json"))?;
    assert_eq!(issue.custom_fields.len(), 3);
    assert!(
        issue
            .custom_fields
            .iter()
            .all(|field| field.value.is_null())
    );
    assert_eq!(issue.attachments.len(), 1);
    assert_eq!(issue.attachments[0].name, "ほげほげ.png");
    assert!(issue.shared_files.is_empty());
    assert!(issue.external_file_links.is_empty());
    assert_eq!(issue.stars.len(), 1);
    assert_eq!(issue.stars[0].id.to_string(), "166");
    Ok(())
}
