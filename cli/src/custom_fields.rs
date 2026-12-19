//! Parse custom fields from individual CLI arguments or a JSON file.

use backlog_core::identifier::{CustomFieldId, CustomFieldItemId};
use backlog_issue::models::CustomFieldInput;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CustomFieldError {
    #[error(
        "Invalid custom field format: '{input}'\nExpected format: id:type:value[:other]\nExamples:\n  - 1:text:Sample text\n  - 2:numeric:123.45\n  - 3:date:2024-06-24\n  - 4:single_list:100:Other description\n  - 5:multiple_list:100,200,300\n  - 6:checkbox:10,20,30\n  - 7:radio:400:Other value"
    )]
    InvalidFormat { input: String },

    #[error(
        "Invalid custom field ID: '{input}' is not a valid number.\nID must be a positive integer."
    )]
    InvalidId { input: String },

    #[error(
        "Unknown custom field type: '{field_type}'.\nValid types are:\n  - text\n  - textarea\n  - numeric\n  - date\n  - single_list\n  - multiple_list\n  - checkbox\n  - radio"
    )]
    UnknownFieldType { field_type: String },

    #[error("Invalid numeric value: '{value}' is not a valid number.\nExamples: 123, 45.67, -89.0")]
    InvalidNumericValue { value: String },

    #[error(
        "Invalid date format: '{value}' is not a valid date.\nExpected format: YYYY-MM-DD\nExample: 2024-06-24"
    )]
    InvalidDateFormat { value: String },

    #[error(
        "Missing ID for list field.\nsingle_list requires an ID.\nFormat: id:single_list:list_id[:other_value]\nExample: 1:single_list:100:Other description"
    )]
    MissingListId,

    #[error(
        "Invalid list IDs: '{value}' contains invalid ID.\nAll IDs must be positive integers separated by commas.\nExample: 1:multiple_list:100,200,300"
    )]
    InvalidListIds { value: String },

    #[error(
        "Custom fields file not found: '{path}'.\nMake sure the file exists and the path is correct."
    )]
    FileNotFound { path: String },

    #[error("Invalid JSON format in '{path}': {error}.\nSee CUSTOM_FIELDS_USAGE.md for examples.")]
    InvalidJson { path: String, error: String },

    #[error("Failed to read file: {0}")]
    FileReadError(#[from] std::io::Error),
}

/// Custom field specification in JSON
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CustomFieldSpec {
    Text {
        value: String,
    },
    #[serde(alias = "textarea")]
    TextArea {
        value: String,
    },
    Numeric {
        value: f64,
    },
    Date {
        value: String,
    },
    SingleList {
        id: u32,
        other_value: Option<String>,
    },
    MultipleList {
        ids: Vec<u32>,
        other_value: Option<String>,
    },
    #[serde(alias = "checkbox")]
    CheckBox {
        ids: Vec<u32>,
    },
    Radio {
        id: u32,
        other_value: Option<String>,
    },
}

impl CustomFieldSpec {
    /// Converts this specification into an issue field value.
    ///
    /// # Errors
    /// Returns an error if a date does not parse as a calendar date.
    pub fn to_input(&self) -> Result<CustomFieldInput, CustomFieldError> {
        self.clone().into_input()
    }

    fn into_input(self) -> Result<CustomFieldInput, CustomFieldError> {
        let item_ids = |ids: Vec<u32>| ids.into_iter().map(CustomFieldItemId::new).collect();
        Ok(match self {
            Self::Text { value } => CustomFieldInput::Text(value),
            Self::TextArea { value } => CustomFieldInput::TextArea(value),
            Self::Numeric { value } => CustomFieldInput::Numeric(value),
            Self::Date { value } => {
                let date = NaiveDate::parse_from_str(&value, "%Y-%m-%d")
                    .map_err(|_| CustomFieldError::InvalidDateFormat { value })?;
                CustomFieldInput::Date(date)
            }
            Self::SingleList { id, other_value } => CustomFieldInput::SingleList {
                id: CustomFieldItemId::new(id),
                other_value,
            },
            Self::MultipleList { ids, other_value } => CustomFieldInput::MultipleList {
                ids: item_ids(ids),
                other_value,
            },
            Self::CheckBox { ids } => CustomFieldInput::CheckBox(item_ids(ids)),
            Self::Radio { id, other_value } => CustomFieldInput::Radio {
                id: CustomFieldItemId::new(id),
                other_value,
            },
        })
    }
}

fn parse_field_id(input: &str) -> Result<CustomFieldId, CustomFieldError> {
    input
        .parse()
        .map(CustomFieldId::new)
        .map_err(|_| CustomFieldError::InvalidId {
            input: input.to_owned(),
        })
}

fn parse_list_ids(value: &str) -> Result<Vec<u32>, CustomFieldError> {
    if value.is_empty() {
        return Ok(Vec::new());
    }

    value
        .split(',')
        .map(|id| id.trim().parse::<u32>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| CustomFieldError::InvalidListIds {
            value: value.to_string(),
        })
}

fn parse_single_id(value: &str) -> Result<u32, CustomFieldError> {
    if value.is_empty() {
        return Err(CustomFieldError::MissingListId);
    }

    value
        .parse::<u32>()
        .map_err(|_| CustomFieldError::InvalidListIds {
            value: value.to_string(),
        })
}

/// Parse custom fields from command line argument
/// Format: "id:type:value" or "id:type:value:other"
/// Examples:
/// - "1:text:Sample text"
/// - "2:numeric:123.45"
/// - "3:date:2024-06-24"
/// - "4:single_list:100:Other description"
/// - "5:multiple_list:100,200,300"
/// - "6:checkbox:10,20,30"
/// - "7:radio:400:Other value"
///
/// # Errors
/// Returns an error for malformed arguments, unknown types, or invalid values.
pub fn parse_custom_field_arg(
    arg: &str,
) -> Result<(CustomFieldId, CustomFieldInput), CustomFieldError> {
    let mut parts = arg.splitn(4, ':');
    let (Some(id), Some(field_type), Some(value)) = (parts.next(), parts.next(), parts.next())
    else {
        return Err(CustomFieldError::InvalidFormat {
            input: arg.to_owned(),
        });
    };

    let id = parse_field_id(id)?;
    let other = parts.next();
    let spec = match field_type {
        "text" => CustomFieldSpec::Text {
            value: value.to_owned(),
        },
        "textarea" => CustomFieldSpec::TextArea {
            value: value.to_owned(),
        },
        "numeric" => CustomFieldSpec::Numeric {
            value: value
                .parse()
                .map_err(|_| CustomFieldError::InvalidNumericValue {
                    value: value.to_owned(),
                })?,
        },
        "date" => CustomFieldSpec::Date {
            value: value.to_owned(),
        },
        "single_list" => CustomFieldSpec::SingleList {
            id: parse_single_id(value)?,
            other_value: other.map(str::to_owned),
        },
        "multiple_list" => CustomFieldSpec::MultipleList {
            ids: parse_list_ids(value)?,
            other_value: other.map(str::to_owned),
        },
        "checkbox" => CustomFieldSpec::CheckBox {
            ids: parse_list_ids(value)?,
        },
        "radio" => CustomFieldSpec::Radio {
            id: parse_single_id(value)?,
            other_value: other.map(str::to_owned),
        },
        _ => {
            return Err(CustomFieldError::UnknownFieldType {
                field_type: field_type.to_owned(),
            });
        }
    };
    Ok((id, spec.into_input()?))
}

/// Parse custom fields from JSON file
/// Expected format:
/// {
///   "1": {"type": "text", "value": "Sample text"},
///   "2": {"type": "numeric", "value": 123.45},
///   "3": {"type": "date", "value": "2024-06-24"},
///   "4": {"type": "single_list", "id": 100, "other_value": "Other"},
///   "5": {"type": "multiple_list", "ids": [100, 200], "other_value": "Other"},
///   "6": {"type": "checkbox", "ids": [10, 20, 30]},
///   "7": {"type": "radio", "id": 400, "other_value": "Other"}
/// }
///
/// # Errors
/// Returns an error if the file cannot be read or contains invalid JSON, IDs, or values.
pub fn parse_custom_fields_json(
    path: &str,
) -> Result<HashMap<CustomFieldId, CustomFieldInput>, CustomFieldError> {
    let content = fs::read_to_string(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            CustomFieldError::FileNotFound {
                path: path.to_string(),
            }
        } else {
            CustomFieldError::FileReadError(e)
        }
    })?;

    let specs: HashMap<String, CustomFieldSpec> =
        serde_json::from_str(&content).map_err(|e| CustomFieldError::InvalidJson {
            path: path.to_string(),
            error: e.to_string(),
        })?;

    specs
        .into_iter()
        .map(|(id, spec)| Ok((parse_field_id(&id)?, spec.into_input()?)))
        .collect()
}

/// Parses multiple arguments. The last value for a repeated ID wins.
///
/// # Errors
/// Returns the first error from [parse_custom_field_arg].
pub fn parse_custom_field_args(
    args: &[String],
) -> Result<HashMap<CustomFieldId, CustomFieldInput>, CustomFieldError> {
    args.iter().map(|arg| parse_custom_field_arg(arg)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use backlog_core::identifier::Identifier;

    #[test]
    fn test_parse_text_field() {
        let result = parse_custom_field_arg("1:text:Sample text");
        assert!(result.is_ok());
        let (id, input) = result.unwrap();
        assert_eq!(id.value(), 1);
        match input {
            CustomFieldInput::Text(value) => assert_eq!(value, "Sample text"),
            _ => panic!("Expected Text variant"),
        }
    }

    #[test]
    fn test_parse_numeric_field() {
        let result = parse_custom_field_arg("2:numeric:123.45");
        assert!(result.is_ok());
        let (id, input) = result.unwrap();
        assert_eq!(id.value(), 2);
        match input {
            CustomFieldInput::Numeric(value) => assert_eq!(value, 123.45),
            _ => panic!("Expected Numeric variant"),
        }
    }

    #[test]
    fn test_parse_date_field() {
        let result = parse_custom_field_arg("3:date:2024-06-24");
        assert!(result.is_ok());
        let (id, input) = result.unwrap();
        assert_eq!(id.value(), 3);
        match input {
            CustomFieldInput::Date(date) => {
                assert_eq!(date, NaiveDate::from_ymd_opt(2024, 6, 24).unwrap());
            }
            _ => panic!("Expected Date variant"),
        }
    }

    #[test]
    fn test_parse_single_list_with_other() {
        let result = parse_custom_field_arg("4:single_list:100:Other description");
        assert!(result.is_ok());
        let (id, input) = result.unwrap();
        assert_eq!(id.value(), 4);
        match input {
            CustomFieldInput::SingleList { id, other_value } => {
                assert_eq!(id, CustomFieldItemId::new(100));
                assert_eq!(other_value, Some("Other description".to_string()));
            }
            _ => panic!("Expected SingleList variant"),
        }
    }

    #[test]
    fn test_parse_multiple_list() {
        let result = parse_custom_field_arg("5:multiple_list:100,200,300");
        assert!(result.is_ok());
        let (id, input) = result.unwrap();
        assert_eq!(id.value(), 5);
        match input {
            CustomFieldInput::MultipleList { ids, other_value } => {
                assert_eq!(
                    ids,
                    vec![
                        CustomFieldItemId::new(100),
                        CustomFieldItemId::new(200),
                        CustomFieldItemId::new(300)
                    ]
                );
                assert_eq!(other_value, None);
            }
            _ => panic!("Expected MultipleList variant"),
        }
    }

    #[test]
    fn test_parse_invalid_format() {
        let result = parse_custom_field_arg("invalid");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Expected format"));
    }

    #[test]
    fn test_parse_invalid_numeric() {
        let result = parse_custom_field_arg("1:numeric:not_a_number");
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("Invalid numeric value")
        );
    }

    #[test]
    fn test_parse_invalid_date() {
        let result = parse_custom_field_arg("1:date:2024/06/24");
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("Invalid date format")
        );
    }
}
