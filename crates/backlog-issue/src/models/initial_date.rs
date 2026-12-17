use backlog_core::Date;
use serde::{Deserialize, Serialize};

#[cfg(feature = "schemars")]
use schemars::JsonSchema;

/// Default date settings for a date custom field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct InitialDate {
    /// Initial date rule code.
    pub id: u32,
    /// Day offset for a relative date, when supplied.
    pub shift: Option<i32>,
    /// Calendar date for a fixed default, when supplied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<Date>,
}
