//! Default values for select menus.

use serde::{Deserialize, Serialize};

use crate::GenericId;

/// A value preselected in a user, role, or channel select menu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectDefaultValue {
    /// The ID of a user, role, or channel (determined by `type`).
    pub id: GenericId,
    #[serde(rename = "type")]
    pub kind: SelectDefaultValueType,
}

str_enum! {
    /// The kind of a select menu default value.
    pub enum SelectDefaultValueType {
        User = "user",
        Role = "role",
        Channel = "channel",
    }
}
