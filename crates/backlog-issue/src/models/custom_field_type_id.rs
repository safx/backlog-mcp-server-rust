use serde_repr::{Deserialize_repr, Serialize_repr};
use std::fmt;

#[cfg(feature = "schemars")]
use schemars::JsonSchema;

/// Type codes for interpreting an issue’s custom field values.
#[repr(i8)]
#[derive(
    Eq, PartialEq, Debug, Clone, Copy, PartialOrd, Ord, Hash, Serialize_repr, Deserialize_repr,
)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
pub enum CustomFieldTypeId {
    /// Single line of text.
    Text = 1,
    /// Multiline text.
    TextArea = 2,
    /// Numeric value.
    Numeric = 3,
    /// Calendar date.
    Date = 4,
    /// One list option.
    SingleList = 5,
    /// Multiple list options.
    MultipleList = 6,
    /// Set of checked options.
    CheckBox = 7,
    /// One radio button selection.
    Radio = 8,
}

impl fmt::Display for CustomFieldTypeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            CustomFieldTypeId::Text => "text",
            CustomFieldTypeId::TextArea => "textarea",
            CustomFieldTypeId::Numeric => "number",
            CustomFieldTypeId::Date => "date",
            CustomFieldTypeId::SingleList => "single_list",
            CustomFieldTypeId::MultipleList => "multiple_list",
            CustomFieldTypeId::CheckBox => "checkbox",
            CustomFieldTypeId::Radio => "radio",
        };
        f.write_str(s)
    }
}
