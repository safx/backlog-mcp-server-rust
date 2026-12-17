use crate::models::CustomFieldInput;
use backlog_core::identifier::CustomFieldId;
use std::{collections::HashMap, fmt::Display};

/// Ordered form pairs for issue creation and updates. Repeated keys are significant.
#[derive(Default)]
pub(super) struct IssueForm(Vec<(String, String)>);

impl IssueForm {
    pub(super) fn field(&mut self, key: &str, value: impl Display) {
        self.0.push((key.to_owned(), value.to_string()));
    }

    pub(super) fn optional(&mut self, key: &str, value: Option<impl Display>) {
        if let Some(value) = value {
            self.field(key, value);
        }
    }

    pub(super) fn array(&mut self, key: &str, values: Option<&[impl Display]>) {
        for value in values.unwrap_or_default() {
            self.field(key, value);
        }
    }

    pub(super) fn finish(
        mut self,
        fields: Option<&HashMap<CustomFieldId, CustomFieldInput>>,
    ) -> Vec<(String, String)> {
        let Some(fields) = fields else {
            return self.0;
        };
        // Sort fields by numeric ID, retaining the caller's order within each selection.
        let mut fields: Vec<_> = fields.iter().collect();
        fields.sort_unstable_by_key(|&(id, _)| *id);
        for (id, input) in fields {
            let key = format!("customField_{id}");
            // Multiple selections use one pair per item, without the usual [] suffix.
            let other = match input {
                CustomFieldInput::MultipleList { ids, other_value } => {
                    self.array(&key, Some(ids));
                    other_value.clone()
                }
                CustomFieldInput::CheckBox(ids) => {
                    self.array(&key, Some(ids));
                    None
                }
                _ => {
                    let (value, other) = input.to_form_value();
                    self.0.push((key, value));
                    other
                }
            };
            if let Some(other) = other {
                self.0.push((format!("customField_{id}_otherValue"), other));
            }
        }
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use backlog_core::identifier::{CustomFieldId, CustomFieldItemId};
    use chrono::NaiveDate;

    #[test]
    fn test_serialize_none_custom_fields() {
        let custom_fields: Option<HashMap<CustomFieldId, CustomFieldInput>> = None;
        let params = IssueForm::default().finish(custom_fields.as_ref());
        assert_eq!(params.len(), 0);
    }

    #[test]
    fn test_serialize_empty_custom_fields() {
        let custom_fields: Option<HashMap<CustomFieldId, CustomFieldInput>> = Some(HashMap::new());
        let params = IssueForm::default().finish(custom_fields.as_ref());
        assert_eq!(params.len(), 0);
    }

    #[test]
    fn test_serialize_text_custom_field() {
        let mut custom_fields = HashMap::new();
        custom_fields.insert(
            CustomFieldId::new(100),
            CustomFieldInput::Text("Test Value".to_string()),
        );
        let custom_fields = Some(custom_fields);

        let params = IssueForm::default().finish(custom_fields.as_ref());

        assert_eq!(params.len(), 1);
        assert_eq!(
            params[0],
            ("customField_100".to_string(), "Test Value".to_string())
        );
    }

    #[test]
    fn test_serialize_numeric_custom_field() {
        let mut custom_fields = HashMap::new();
        custom_fields.insert(CustomFieldId::new(101), CustomFieldInput::Numeric(123.45));
        let custom_fields = Some(custom_fields);

        let params = IssueForm::default().finish(custom_fields.as_ref());

        assert_eq!(params.len(), 1);
        assert_eq!(
            params[0],
            ("customField_101".to_string(), "123.45".to_string())
        );
    }

    #[test]
    fn test_serialize_date_custom_field() {
        let mut custom_fields = HashMap::new();
        custom_fields.insert(
            CustomFieldId::new(102),
            CustomFieldInput::Date(NaiveDate::from_ymd_opt(2024, 1, 15).unwrap()),
        );
        let custom_fields = Some(custom_fields);

        let params = IssueForm::default().finish(custom_fields.as_ref());

        assert_eq!(params.len(), 1);
        assert_eq!(
            params[0],
            ("customField_102".to_string(), "2024-01-15".to_string())
        );
    }

    #[test]
    fn test_serialize_single_list_with_other() {
        let mut custom_fields = HashMap::new();
        custom_fields.insert(
            CustomFieldId::new(103),
            CustomFieldInput::SingleList {
                id: CustomFieldItemId::new(200),
                other_value: Some("Custom value".to_string()),
            },
        );
        let custom_fields = Some(custom_fields);

        let params = IssueForm::default().finish(custom_fields.as_ref());

        assert_eq!(params.len(), 2);
        assert_eq!(
            params[0],
            ("customField_103".to_string(), "200".to_string())
        );
        assert_eq!(
            params[1],
            (
                "customField_103_otherValue".to_string(),
                "Custom value".to_string()
            )
        );
    }

    #[test]
    fn test_serialize_multiple_list() {
        let mut custom_fields = HashMap::new();
        custom_fields.insert(
            CustomFieldId::new(104),
            CustomFieldInput::MultipleList {
                ids: vec![
                    CustomFieldItemId::new(201),
                    CustomFieldItemId::new(202),
                    CustomFieldItemId::new(203),
                ],
                other_value: None,
            },
        );
        let custom_fields = Some(custom_fields);

        let params = IssueForm::default().finish(custom_fields.as_ref());

        assert_eq!(params.len(), 3);
        assert_eq!(
            params[0],
            ("customField_104".to_string(), "201".to_string())
        );
        assert_eq!(
            params[1],
            ("customField_104".to_string(), "202".to_string())
        );
        assert_eq!(
            params[2],
            ("customField_104".to_string(), "203".to_string())
        );
    }

    #[test]
    fn test_serialize_multiple_list_with_other() {
        let mut custom_fields = HashMap::new();
        custom_fields.insert(
            CustomFieldId::new(105),
            CustomFieldInput::MultipleList {
                ids: vec![CustomFieldItemId::new(210), CustomFieldItemId::new(211)],
                other_value: Some("Other value".to_string()),
            },
        );
        let custom_fields = Some(custom_fields);

        let params = IssueForm::default().finish(custom_fields.as_ref());

        assert_eq!(params.len(), 3);
        assert_eq!(
            params[0],
            ("customField_105".to_string(), "210".to_string())
        );
        assert_eq!(
            params[1],
            ("customField_105".to_string(), "211".to_string())
        );
        assert_eq!(
            params[2],
            (
                "customField_105_otherValue".to_string(),
                "Other value".to_string()
            )
        );
    }

    #[test]
    fn test_serialize_checkbox() {
        let mut custom_fields = HashMap::new();
        custom_fields.insert(
            CustomFieldId::new(106),
            CustomFieldInput::CheckBox(vec![
                CustomFieldItemId::new(301),
                CustomFieldItemId::new(302),
            ]),
        );
        let custom_fields = Some(custom_fields);

        let params = IssueForm::default().finish(custom_fields.as_ref());

        assert_eq!(params.len(), 2);
        assert_eq!(
            params[0],
            ("customField_106".to_string(), "301".to_string())
        );
        assert_eq!(
            params[1],
            ("customField_106".to_string(), "302".to_string())
        );
    }

    #[test]
    fn test_serialize_radio_with_other() {
        let mut custom_fields = HashMap::new();
        custom_fields.insert(
            CustomFieldId::new(107),
            CustomFieldInput::Radio {
                id: CustomFieldItemId::new(400),
                other_value: Some("Radio other".to_string()),
            },
        );
        let custom_fields = Some(custom_fields);

        let params = IssueForm::default().finish(custom_fields.as_ref());

        assert_eq!(params.len(), 2);
        assert_eq!(
            params[0],
            ("customField_107".to_string(), "400".to_string())
        );
        assert_eq!(
            params[1],
            (
                "customField_107_otherValue".to_string(),
                "Radio other".to_string()
            )
        );
    }

    #[test]
    fn test_serialize_mixed_custom_fields() {
        let mut custom_fields = HashMap::new();
        custom_fields.insert(
            CustomFieldId::new(100),
            CustomFieldInput::Text("Text".to_string()),
        );
        custom_fields.insert(CustomFieldId::new(101), CustomFieldInput::Numeric(42.0));
        custom_fields.insert(
            CustomFieldId::new(102),
            CustomFieldInput::MultipleList {
                ids: vec![CustomFieldItemId::new(500), CustomFieldItemId::new(501)],
                other_value: None,
            },
        );
        let custom_fields = Some(custom_fields);

        let params = IssueForm::default().finish(custom_fields.as_ref());

        // Total: 1 (text) + 1 (numeric) + 2 (multiple list) = 4
        assert_eq!(params.len(), 4);

        assert!(params.contains(&("customField_100".to_string(), "Text".to_string())));
        assert!(params.contains(&("customField_101".to_string(), "42".to_string())));
        assert!(params.contains(&("customField_102".to_string(), "500".to_string())));
        assert!(params.contains(&("customField_102".to_string(), "501".to_string())));
    }
}
