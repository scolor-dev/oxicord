//! セレクトメニューの初期値。

use serde::{Deserialize, Serialize};

use crate::GenericId;

/// ユーザー・ロール・チャンネルのセレクトメニューで、最初から選んでおく値。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectDefaultValue {
    /// ユーザー・ロール・チャンネルの ID (`type` で決まる)。
    pub id: GenericId,
    #[serde(rename = "type")]
    pub kind: SelectDefaultValueType,
}

str_enum! {
    /// セレクトメニューの初期値の種類。
    pub enum SelectDefaultValueType {
        User = "user",
        Role = "role",
        Channel = "channel",
    }
}
