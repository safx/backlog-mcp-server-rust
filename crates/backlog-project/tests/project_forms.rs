#![cfg(feature = "writable")]

use backlog_api_core::{IntoRequest, Result};
use backlog_core::{
    TextFormattingRule,
    identifier::{IssueTypeId, ProjectId},
};
use backlog_project::api::{AddCustomFieldParams, AddProjectParams, UpdateProjectParams};

#[test]
fn add_project_keeps_form_order_and_escapes_only_on_send() -> Result<()> {
    let params = AddProjectParams::new("A & B", "TEST")
        .chart_enabled(true)
        .use_resolved_for_chart(false)
        .subtasking_enabled(true)
        .project_leader_can_edit_project_leader(false)
        .use_wiki(true)
        .use_file_sharing(false)
        .use_wiki_tree_view(true)
        .use_subversion(false)
        .use_git(true)
        .use_original_image_size_at_wiki(false)
        .text_formatting_rule("custom+rule")
        .use_dev_attributes(true);
    let pairs = Vec::<(String, String)>::from(&params);
    assert_eq!(
        serde_json::to_value(params.to_form())?,
        serde_json::to_value(&pairs)?
    );
    assert_eq!(pairs[0].1, "A & B");

    let request = params.to_http_request(&"https://example.com".parse()?)?;
    assert_eq!(request.method(), "POST");
    assert_eq!(request.uri().path(), "/api/v2/projects");
    let expected = concat!(
        "name=A+%26+B&key=TEST&chartEnabled=true&useResolvedForChart=false",
        "&subtaskingEnabled=true&projectLeaderCanEditProjectLeader=false",
        "&useWiki=true&useFileSharing=false&useWikiTreeView=true&useSubversion=false",
        "&useGit=true&useOriginalImageSizeAtWiki=false&textFormattingRule=custom%2Brule",
        "&useDevAttributes=true",
    );
    assert_eq!(request.body(), expected.as_bytes());
    Ok(())
}

#[test]
fn update_project_keeps_empty_and_false_values_and_omits_unset_fields() -> Result<()> {
    let params = UpdateProjectParams::new(ProjectId::new(42))
        .name("")
        .key("NEW")
        .chart_enabled(false)
        .use_resolved_for_chart(true)
        .subtasking_enabled(false)
        .project_leader_can_edit_project_leader(true)
        .use_wiki(false)
        .use_file_sharing(true)
        .use_wiki_tree_view(false)
        .use_subversion(true)
        .use_git(false)
        .use_original_image_size_at_wiki(true)
        .text_formatting_rule(TextFormattingRule::Backlog)
        .archived(false)
        .use_dev_attributes(false);
    let pairs = Vec::<(String, String)>::from(&params);
    assert_eq!(
        serde_json::to_value(params.to_form())?,
        serde_json::to_value(&pairs)?
    );

    let base = "https://example.com".parse()?;
    let request = params.to_http_request(&base)?;
    assert_eq!(request.method(), "PATCH");
    assert_eq!(request.uri().path(), "/api/v2/projects/42");
    let expected = concat!(
        "name=&key=NEW&chartEnabled=false&useResolvedForChart=true",
        "&subtaskingEnabled=false&projectLeaderCanEditProjectLeader=true",
        "&useWiki=false&useFileSharing=true&useWikiTreeView=false&useSubversion=true",
        "&useGit=false&useOriginalImageSizeAtWiki=true&textFormattingRule=backlog",
        "&archived=false&useDevAttributes=false",
    );
    assert_eq!(request.body(), expected.as_bytes());
    let sparse = UpdateProjectParams::new(ProjectId::new(42)).use_git(false);
    assert_eq!(sparse.to_http_request(&base)?.body(), b"useGit=false");
    Ok(())
}

#[test]
fn custom_field_constructors_send_the_numeric_type_and_only_supplied_items() -> Result<()> {
    let project = ProjectId::new(42);
    let base = "https://example.com".parse()?;
    for (params, id) in [
        (AddCustomFieldParams::text(project, "F"), 1),
        (AddCustomFieldParams::textarea(project, "F"), 2),
        (AddCustomFieldParams::numeric(project, "F"), 3),
        (AddCustomFieldParams::date(project, "F"), 4),
        (AddCustomFieldParams::single_list(project, "F", vec![]), 5),
        (AddCustomFieldParams::multiple_list(project, "F", vec![]), 6),
        (AddCustomFieldParams::checkbox(project, "F"), 7),
        (AddCustomFieldParams::radio(project, "F"), 8),
    ] {
        assert_eq!(params.items, matches!(id, 5 | 6).then(Vec::new));
        let request = params.to_http_request(&base)?;
        assert_eq!(request.method(), "POST");
        assert_eq!(request.uri().path(), "/api/v2/projects/42/customFields");
        assert_eq!(request.body(), format!("typeId={id}&name=F").as_bytes());
    }
    Ok(())
}

#[test]
fn custom_field_request_prepends_type_id_to_the_ordered_form_pairs() -> Result<()> {
    let params = AddCustomFieldParams::multiple_list(
        ProjectId::new(42),
        "F",
        vec!["B + C".into(), "A".into()],
    )
    .with_applicable_issue_types(vec![IssueTypeId::new(7), IssueTypeId::new(3)])
    .with_description("")
    .with_required(false);
    let mut pairs = Vec::<(String, String)>::from(&params);
    assert_eq!(params.to_form(), pairs);
    pairs.insert(0, ("typeId".into(), "6".into()));
    assert_eq!(
        serde_json::to_value(IntoRequest::to_form(&params))?,
        serde_json::to_value(pairs)?
    );
    let request = params.to_http_request(&"https://example.com".parse()?)?;
    let expected = concat!(
        "typeId=6&name=F&applicableIssueTypes%5B%5D=7&applicableIssueTypes%5B%5D=3",
        "&description=&required=false&items%5B%5D=B+%2B+C&items%5B%5D=A",
    );
    assert_eq!(request.body(), expected.as_bytes());
    Ok(())
}
