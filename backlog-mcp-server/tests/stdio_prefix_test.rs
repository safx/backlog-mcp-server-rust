mod common;

use common::{call, exchange};
use serde_json::json;
use wiremock::MockServer;

#[tokio::test]
async fn prefix_changes_only_tool_names_and_routes() {
    let server = MockServer::start().await;
    let list = json!({"jsonrpc":"2.0","id":2,"method":"tools/list"});
    let plain = exchange(&server, "", vec![list.clone()]).await;
    let prefixed = exchange(
        &server,
        "test_",
        vec![list, call(3, "issue_details_get", json!({}))],
    )
    .await;

    let mut expected = plain[1]["result"]["tools"].as_array().unwrap().clone();
    assert!(!expected.is_empty());
    for tool in &mut expected {
        tool["name"] = json!(format!("test_{}", tool["name"].as_str().unwrap()));
    }
    let mut actual = prefixed[1]["result"]["tools"].as_array().unwrap().clone();
    for tools in [&mut expected, &mut actual] {
        tools.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    }
    assert_eq!(actual, expected);
    assert_eq!(prefixed[2]["error"]["code"], -32602);
}
