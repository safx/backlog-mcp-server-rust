mod common;

use common::{call, content, exchange};
use serde_json::json;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

#[tokio::test]
async fn custom_field_tool_preserves_list_items_and_examples() {
    let server = MockServer::start().await;
    let items = json!([
        {"id": 20, "name": "Blue", "displayOrder": 1},
        {"id": 30, "name": "Green", "displayOrder": 2},
        {"id": 40, "name": "Red", "displayOrder": 3},
    ]);
    let fields: Vec<_> = (5..=8)
        .map(|type_id| {
            json!({
                "id": type_id, "projectId": 1, "name": "Color", "typeId": type_id,
                "description": "", "required": false, "applicableIssueTypes": null,
                "displayOrder": 0, "items": items,
            })
        })
        .collect();

    Mock::given(method("GET"))
        .and(path("/api/v2/projects/TEST_PROJECT/customFields"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fields))
        .expect(1)
        .mount(&server)
        .await;
    let request = call(
        2,
        "test_project_custom_field_list_get",
        json!({"project_id_or_key": "TEST_PROJECT"}),
    );
    let replies = exchange(&server, "test_", vec![request]).await;
    let response = content(&replies[1]);
    let fields = response.as_array().unwrap();
    assert_eq!(fields.len(), 4);
    for (type_id, field) in (5..=8).zip(fields) {
        let example = match type_id {
            5 | 8 => json!("Blue"),
            _ => json!(["Blue", "Green"]),
        };
        assert_eq!(
            field,
            &json!({
                "id": type_id, "name": "Color", "typeId": type_id,
                "description": "", "required": false, "applicableIssueTypes": null,
                "items": items, "example": example,
            })
        );
    }
}
