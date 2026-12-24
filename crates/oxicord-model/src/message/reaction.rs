//! Reactions.

use serde::{Deserialize, Serialize};

use crate::PartialEmoji;

/// A reaction on a message (per emoji).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reaction {
    /// The count (including super reactions).
    pub count: u32,
    /// The breakdown into normal and super reactions.
    pub count_details: ReactionCountDetails,
    /// Whether you reacted.
    pub me: bool,
    /// Whether you reacted with a super reaction.
    pub me_burst: bool,
    pub emoji: PartialEmoji,
    /// Super reaction colors (hex).
    #[serde(default)]
    pub burst_colors: Vec<String>,
}

/// The breakdown of reaction counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ReactionCountDetails {
    /// The number of super reactions.
    pub burst: u32,
    /// The number of normal reactions.
    pub normal: u32,
}

int_enum! {
    /// The type of a reaction (such as when getting the users who reacted).
    pub enum ReactionType: u8 {
        /// A normal reaction.
        Normal = 0,
        /// A super reaction.
        Burst = 1,
    }
}
