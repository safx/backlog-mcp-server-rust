use backlog_core::identifier::CustomListItemId;
use serde::{Deserialize, Serialize};

#[cfg(feature = "schemars")]
use schemars::JsonSchema;

/// An available option in a custom field list.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ListItem {
    /// ID identifying the option in the list.
    pub id: CustomListItemId,
    /// Label shown when selecting an option.
    pub name: String,
    /// Sort position assigned by the project.
    pub display_order: i32,
}
