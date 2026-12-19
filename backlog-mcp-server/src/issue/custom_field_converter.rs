use crate::error::{Error, Result};
use backlog_api_client::client::BacklogApiClient;
use backlog_core::{
    ProjectIdOrKey,
    identifier::{CustomFieldId, CustomFieldItemId},
};
use backlog_domain_models::{CustomFieldSettings, CustomFieldType, ListSettings};
use backlog_issue::models::CustomFieldInput;
use backlog_project::GetCustomFieldListParams;
use serde_json::Value;
use std::collections::HashMap;
use std::str::FromStr;

pub async fn resolve_custom_fields(
    client: &BacklogApiClient,
    project_id_or_key: &ProjectIdOrKey,
    fields_by_name: HashMap<String, Value>,
) -> Result<HashMap<CustomFieldId, CustomFieldInput>> {
    let params = GetCustomFieldListParams::new(project_id_or_key.clone());
    let custom_fields = client.project().get_custom_field_list(params).await?;

    let definitions: HashMap<_, _> = custom_fields
        .iter()
        .map(|field| (field.name.as_str(), field))
        .collect();

    let mut result = HashMap::with_capacity(fields_by_name.len());
    for (name, value) in fields_by_name {
        let field = definitions
            .get(name.as_str())
            .ok_or_else(|| Error::Server(format!("Custom field '{name}' not found in project")))?;
        result.insert(field.id, convert_value_to_input(field, value)?);
    }
    Ok(result)
}

fn option_id(settings: &ListSettings, field_name: &str, name: &str) -> Result<CustomFieldItemId> {
    settings.items.iter()
        .find(|item| item.name == name)
        .map(|item| item.id)
        .ok_or_else(|| {
            let options = settings.items.iter()
                .map(|item| format!("'{}'", item.name))
                .collect::<Vec<_>>()
                .join(", ");
            Error::Server(format!(
                "Custom field '{field_name}': option '{name}' not found. Available options: {options}"
            ))
        })
}

fn convert_value_to_input(field: &CustomFieldType, value: Value) -> Result<CustomFieldInput> {
    let field_name = &field.name;
    let string_value = |value| match value {
        Value::String(text) => Ok(text),
        _ => Err(Error::Server(format!(
            "Custom field '{field_name}' expects a string value"
        ))),
    };

    match &field.settings {
        CustomFieldSettings::Text => Ok(CustomFieldInput::Text(string_value(value)?)),
        CustomFieldSettings::TextArea => Ok(CustomFieldInput::TextArea(string_value(value)?)),
        CustomFieldSettings::Numeric(_) => value
            .as_f64()
            .map(CustomFieldInput::Numeric)
            .ok_or_else(|| {
                Error::Server(format!(
                    "Custom field '{field_name}' expects a numeric value"
                ))
            }),
        CustomFieldSettings::Date(_) => {
            let text = value.as_str().ok_or_else(|| {
                Error::Server(format!(
                    "Custom field '{field_name}' expects a date string in yyyy-MM-dd format"
                ))
            })?;
            let date = backlog_core::Date::from_str(text).map_err(|_| {
                Error::Server(format!(
                    "Custom field '{field_name}' expects date in yyyy-MM-dd format"
                ))
            })?;
            Ok(CustomFieldInput::Date(date.into()))
        }
        CustomFieldSettings::SingleList(settings) => {
            let (name, other_value) = parse_single_list_value(&value, field_name)?;
            Ok(CustomFieldInput::SingleList {
                id: option_id(settings, field_name, name)?,
                other_value,
            })
        }
        CustomFieldSettings::MultipleList(settings) => {
            let (names, other_value) = parse_multiple_list_value(&value, field_name)?;
            let ids = names
                .into_iter()
                .map(|name| option_id(settings, field_name, name))
                .collect::<Result<_>>()?;
            Ok(CustomFieldInput::MultipleList { ids, other_value })
        }
        CustomFieldSettings::Checkbox(settings) => {
            let invalid = || {
                Error::Server(format!(
                    "Custom field '{field_name}' expects an array of strings"
                ))
            };
            let items = value.as_array().ok_or_else(invalid)?;
            let mut ids = Vec::with_capacity(items.len());
            for item in items {
                let name = item.as_str().ok_or_else(invalid)?;
                ids.push(option_id(settings, field_name, name)?);
            }
            Ok(CustomFieldInput::CheckBox(ids))
        }
        CustomFieldSettings::Radio(settings) => Ok(CustomFieldInput::Radio {
            id: option_id(settings, field_name, &string_value(value)?)?,
            other_value: None,
        }),
    }
}

fn parse_single_list_value<'a>(
    value: &'a Value,
    field_name: &str,
) -> Result<(&'a str, Option<String>)> {
    match value {
        Value::String(s) => Ok((s, None)),
        Value::Object(obj) => {
            let name = obj.get("name").and_then(Value::as_str).ok_or_else(|| {
                Error::Server(format!(
                    "Custom field '{field_name}' object must have a 'name' field"
                ))
            })?;
            let other = obj.get("other").and_then(Value::as_str).map(str::to_owned);
            Ok((name, other))
        }
        _ => Err(Error::Server(format!(
            "Custom field '{field_name}' expects a string or object with 'name' field"
        ))),
    }
}

fn parse_multiple_list_value<'a>(
    value: &'a Value,
    field_name: &str,
) -> Result<(Vec<&'a str>, Option<String>)> {
    let (items, other, label) = match value {
        Value::Array(items) => (items, None, "array"),
        Value::Object(obj) => {
            let items = obj.get("items").and_then(Value::as_array).ok_or_else(|| {
                Error::Server(format!(
                    "Custom field '{field_name}' object must have an 'items' array"
                ))
            })?;
            let other = obj.get("other").and_then(Value::as_str).map(str::to_owned);
            (items, other, "items array")
        }
        _ => {
            return Err(Error::Server(format!(
                "Custom field '{field_name}' expects an array or object with 'items' array"
            )));
        }
    };
    let names = items
        .iter()
        .map(|v| {
            v.as_str().ok_or_else(|| {
                Error::Server(format!(
                    "Custom field '{field_name}' {label} must contain strings"
                ))
            })
        })
        .collect::<Result<_>>()?;
    Ok((names, other))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_parse_single_list_value_string() {
        let value = json!("High");
        let (name, other) = parse_single_list_value(&value, "Priority").unwrap();
        assert_eq!(name, "High");
        assert_eq!(other, None);
    }

    #[test]
    fn test_parse_single_list_value_object() {
        let value = json!({"name": "Other", "other": "Custom value"});
        let (name, other) = parse_single_list_value(&value, "Priority").unwrap();
        assert_eq!(name, "Other");
        assert_eq!(other, Some("Custom value".to_string()));
    }

    #[test]
    fn test_parse_multiple_list_value_array() {
        let value = json!(["Backend", "Frontend"]);
        let (names, other) = parse_multiple_list_value(&value, "Tags").unwrap();
        assert_eq!(names, vec!["Backend", "Frontend"]);
        assert_eq!(other, None);
    }

    #[test]
    fn test_parse_multiple_list_value_object() {
        let value = json!({"items": ["Backend", "Frontend"], "other": "Custom tag"});
        let (names, other) = parse_multiple_list_value(&value, "Tags").unwrap();
        assert_eq!(names, vec!["Backend", "Frontend"]);
        assert_eq!(other, Some("Custom tag".to_string()));
    }

    #[test]
    fn option_errors_identify_the_field_and_available_values() {
        for (type_id, value) in [
            (5, json!("C")),
            (6, json!(["C"])),
            (7, json!(["C"])),
            (8, json!("C")),
        ] {
            let field: CustomFieldType = serde_json::from_value(json!({
                "id": 42, "projectId": 1, "name": "Choice", "typeId": type_id,
                "description": "", "required": false, "displayOrder": 0,
                "items": [{"id": 1, "name": "B", "displayOrder": 1}, {"id": 2, "name": "A", "displayOrder": 2}]
            })).unwrap();
            let error = convert_value_to_input(&field, value).unwrap_err();
            assert_eq!(
                error.to_string(),
                "Server error: Custom field 'Choice': option 'C' not found. Available options: 'B', 'A'"
            );
        }
    }

    #[test]
    fn multiple_list_keeps_distinct_validation_errors_for_arrays_and_objects() {
        for (value, reason) in [
            (json!(["A", null]), "array must contain strings"),
            (json!({"items": [null]}), "items array must contain strings"),
            (json!({"items": "A"}), "object must have an 'items' array"),
        ] {
            let error = parse_multiple_list_value(&value, "Tags").unwrap_err();
            assert_eq!(
                error.to_string(),
                format!("Server error: Custom field 'Tags' {reason}")
            );
        }
    }
}
