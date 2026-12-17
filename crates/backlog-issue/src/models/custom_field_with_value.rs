use super::{CustomField, CustomFieldTypeId, CustomFieldValue};
use backlog_core::identifier::CustomFieldId;
use chrono::NaiveDate;
use serde::{Deserialize, Deserializer, de::Error};
use serde_json::Value;

#[cfg(feature = "schemars")]
use schemars::JsonSchema;

/// A custom field whose JSON value has been decoded according to its type ID.
///
/// Deserialization requires a non-null value of the declared type. Use
/// [`CustomField`] to retain unset fields and their raw JSON values.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
pub struct CustomFieldWithValue {
    /// The ID of the custom field.
    pub id: CustomFieldId,
    /// The field type ID.
    pub field_type_id: CustomFieldTypeId,
    /// The name of the custom field.
    pub name: String,
    /// The strongly typed value of the custom field.
    pub value: CustomFieldValue,
}

impl<'de> Deserialize<'de> for CustomFieldWithValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let CustomField {
            id,
            field_type_id,
            name,
            value,
            other_value,
        } = CustomField::deserialize(deserializer)?;
        let other_value = match other_value {
            Some(Value::String(text)) => Some(text),
            _ => None,
        };
        let expected = |kind: &str| {
            D::Error::custom(format_args!(
                "Expected {kind} for {field_type_id:?} field '{name}' (id: {id})"
            ))
        };
        let invalid_selection = |kind: &str, error: serde_json::Error| {
            D::Error::custom(format_args!(
                "Failed to parse {field_type_id:?} {kind} for field '{name}' (id: {id}): {error}"
            ))
        };

        let value = match field_type_id {
            CustomFieldTypeId::Text | CustomFieldTypeId::TextArea => {
                let Value::String(text) = value else {
                    return Err(expected("string"));
                };
                if field_type_id == CustomFieldTypeId::Text {
                    CustomFieldValue::Text(text)
                } else {
                    CustomFieldValue::TextArea(text)
                }
            }
            CustomFieldTypeId::Numeric => {
                CustomFieldValue::Numeric(value.as_f64().ok_or_else(|| expected("number"))?)
            }
            CustomFieldTypeId::Date => {
                let date = value.as_str().ok_or_else(|| expected("string"))?;
                let date = NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|error| {
                    D::Error::custom(format_args!(
                        "Invalid date format for field '{name}' (id: {id}): {error}"
                    ))
                })?;
                CustomFieldValue::Date(date)
            }
            CustomFieldTypeId::SingleList => CustomFieldValue::SingleList {
                item: serde_json::from_value(value).map_err(|e| invalid_selection("item", e))?,
                other_value,
            },
            CustomFieldTypeId::MultipleList => CustomFieldValue::MultipleList {
                items: serde_json::from_value(value).map_err(|e| invalid_selection("items", e))?,
                other_value,
            },
            CustomFieldTypeId::CheckBox => CustomFieldValue::CheckBox(
                serde_json::from_value(value).map_err(|e| invalid_selection("items", e))?,
            ),
            CustomFieldTypeId::Radio => CustomFieldValue::Radio {
                item: serde_json::from_value(value).map_err(|e| invalid_selection("item", e))?,
                other_value,
            },
        };
        Ok(Self {
            id,
            field_type_id,
            name,
            value,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use backlog_core::identifier::CustomFieldItemId;

    #[test]
    fn test_deserialize_text_field() {
        let json = r#"{
            "id": 1,
            "fieldTypeId": 1,
            "name": "テキストフィールド",
            "value": "サンプルテキスト"
        }"#;

        let field: CustomFieldWithValue = serde_json::from_str(json).unwrap();
        assert_eq!(field.id, CustomFieldId::new(1));
        assert_eq!(field.field_type_id, CustomFieldTypeId::Text);
        assert_eq!(field.name, "テキストフィールド");

        match field.value {
            CustomFieldValue::Text(ref s) => assert_eq!(s, "サンプルテキスト"),
            _ => panic!("Expected Text variant"),
        }
    }

    #[test]
    fn test_deserialize_numeric_field() {
        let json = r#"{
            "id": 2,
            "fieldTypeId": 3,
            "name": "数値フィールド",
            "value": 42.5
        }"#;

        let field: CustomFieldWithValue = serde_json::from_str(json).unwrap();
        assert_eq!(field.field_type_id, CustomFieldTypeId::Numeric);

        match field.value {
            CustomFieldValue::Numeric(n) => assert_eq!(n, 42.5),
            _ => panic!("Expected Numeric variant"),
        }
    }

    #[test]
    fn test_deserialize_date_field() {
        let json = r#"{
            "id": 3,
            "fieldTypeId": 4,
            "name": "日付フィールド",
            "value": "2024-06-24"
        }"#;

        let field: CustomFieldWithValue = serde_json::from_str(json).unwrap();
        assert_eq!(field.field_type_id, CustomFieldTypeId::Date);

        match field.value {
            CustomFieldValue::Date(d) => {
                assert_eq!(d, NaiveDate::from_ymd_opt(2024, 6, 24).unwrap());
            }
            _ => panic!("Expected Date variant"),
        }
    }

    #[test]
    fn test_deserialize_single_list_field() {
        let json = r#"{
            "id": 4,
            "fieldTypeId": 5,
            "name": "単一選択リスト",
            "value": {"id": 123, "name": "選択肢A"},
            "otherValue": "その他の説明"
        }"#;

        let field: CustomFieldWithValue = serde_json::from_str(json).unwrap();
        assert_eq!(field.field_type_id, CustomFieldTypeId::SingleList);

        match &field.value {
            CustomFieldValue::SingleList { item, other_value } => {
                assert_eq!(item.id, CustomFieldItemId::new(123));
                assert_eq!(item.name, "選択肢A");
                assert_eq!(other_value, &Some("その他の説明".to_string()));
            }
            _ => panic!("Expected SingleList variant"),
        }
    }

    #[test]
    fn test_deserialize_multiple_list_field() {
        let json = r#"{
            "id": 5,
            "fieldTypeId": 6,
            "name": "複数選択リスト",
            "value": [
                {"id": 100, "name": "選択肢1"},
                {"id": 200, "name": "選択肢2"}
            ]
        }"#;

        let field: CustomFieldWithValue = serde_json::from_str(json).unwrap();
        assert_eq!(field.field_type_id, CustomFieldTypeId::MultipleList);

        match &field.value {
            CustomFieldValue::MultipleList { items, other_value } => {
                assert_eq!(items.len(), 2);
                assert_eq!(items[0].id, CustomFieldItemId::new(100));
                assert_eq!(items[1].id, CustomFieldItemId::new(200));
                assert_eq!(other_value, &None);
            }
            _ => panic!("Expected MultipleList variant"),
        }
    }
}
