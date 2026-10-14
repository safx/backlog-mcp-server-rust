use rmcp::{ErrorData as McpError, model::ContentBlock};
use serde::Serialize;
use serde_json::{Map, Value};
use std::cmp::Ordering;

pub(crate) enum MatchResult<T> {
    Exact(T),
    Suggestion(Vec<String>),
    None,
}

pub(crate) fn find_by_name_from_array<T: Clone>(
    array: &[T],
    name: &str,
    name_getter: impl Fn(&T) -> &String,
) -> MatchResult<T> {
    let preprocessed_name = |name: &str| name.to_lowercase().replace([' ', '　'], "");

    let name = preprocessed_name(name);

    for m in array {
        if preprocessed_name(name_getter(m)) == name {
            return MatchResult::Exact(m.clone());
        }
    }

    let get_prefix_length = |s1: &str, s2: &str| {
        s1.chars()
            .zip(s2.chars())
            .take_while(|(c1, c2)| c1 == c2)
            .count()
    };

    let mut candidates = Vec::new();
    for m in array {
        let dist = strsim::levenshtein(&name, &preprocessed_name(name_getter(m)));
        if dist <= 2 {
            let prefix_len = get_prefix_length(&name, name_getter(m));
            candidates.push((name_getter(m), dist, prefix_len));
        }
    }

    if candidates.is_empty() {
        MatchResult::None
    } else {
        candidates.sort_by(|a, b| match a.1.cmp(&b.1) {
            Ordering::Equal => b.2.cmp(&a.2),
            other => other,
        });
        MatchResult::Suggestion(
            candidates
                .into_iter()
                .map(|(name, _, _)| name.clone())
                .collect(),
        )
    }
}

/// Serializes a tool result, reducing every embedded Backlog user to `{id, userId, name}`.
/// This happens at the MCP boundary instead of on the library `User` type, which the CLI shares.
pub(crate) fn json_block<T: Serialize>(value: T) -> Result<ContentBlock, McpError> {
    let mut value = serde_json::to_value(value)
        .map_err(|error| McpError::internal_error(error.to_string(), None))?;
    strip_user_private_fields(&mut value);
    ContentBlock::json(value)
}

const USER_PRIVATE_FIELDS: [&str; 4] = ["mailAddress", "lastLoginTime", "lang", "roleType"];

/// Checks value types, not just key names: `customFields` is keyed by free-form field names, so
/// a custom field called "mailAddress" (always an object) must not make its siblings disappear.
fn is_user(map: &Map<String, Value>) -> bool {
    map.get("mailAddress").is_some_and(Value::is_string)
        && map.get("id").is_some_and(Value::is_number)
        && map.get("name").is_some_and(Value::is_string)
}

fn strip_user_private_fields(value: &mut Value) {
    match value {
        Value::Object(map) => {
            if is_user(map) {
                for key in USER_PRIVATE_FIELDS {
                    map.remove(key);
                }
            }
            map.values_mut().for_each(strip_user_private_fields);
        }
        Value::Array(items) => items.iter_mut().for_each(strip_user_private_fields),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn payload(block: ContentBlock) -> Value {
        let block = serde_json::to_value(block).unwrap();
        serde_json::from_str(block["text"].as_str().unwrap()).unwrap()
    }

    #[test]
    fn json_block_strips_user_private_fields_recursively() {
        let user = json!({"id": 1, "userId": "u", "name": "N", "roleType": 1, "lang": "ja",
            "mailAddress": "u@example.com", "lastLoginTime": "2026-01-01T00:00:00Z"});
        let out = payload(
            json_block(json!({
                "createdUser": user,
                "attachments": [{"id": 2, "createdUser": user}],
                "space": {"lang": "ja", "name": "s"}
            }))
            .unwrap(),
        );
        let slim = json!({"id": 1, "userId": "u", "name": "N"});
        assert_eq!(out["createdUser"], slim);
        assert_eq!(out["attachments"][0]["createdUser"], slim);
        assert_eq!(out["space"], json!({"lang": "ja", "name": "s"}));
    }

    #[test]
    fn json_block_keeps_custom_fields_named_like_user_keys() {
        let field = |id: u32| json!({"id": id, "fieldTypeId": "text", "value": "v"});
        let out = payload(
            json_block(json!({
                "createdUser": {"id": 1, "name": "N", "mailAddress": "u@example.com", "roleType": 1},
                "customFields": {"mailAddress": field(1), "lang": field(2),
                    "roleType": field(3), "lastLoginTime": field(4)}
            }))
            .unwrap(),
        );
        assert_eq!(out["createdUser"], json!({"id": 1, "name": "N"}));
        let fields = out["customFields"].as_object().unwrap();
        assert_eq!(fields.len(), 4);
        for key in USER_PRIVATE_FIELDS {
            assert_eq!(fields[key]["fieldTypeId"], json!("text"), "{key}");
        }
    }
}
