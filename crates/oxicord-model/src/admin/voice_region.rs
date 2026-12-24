//! ボイスのリージョン (developers/resources/voice.mdx の Voice Region)。

use serde::{Deserialize, Serialize};

/// ボイスのリージョン (`GET /voice/regions`, `GET /guilds/{id}/regions`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceRegion {
    pub id: String,
    pub name: String,
    /// 自分にいちばん近いサーバーか (1 つだけ `true`)。
    pub optimal: bool,
    /// 非推奨か (切り替え先にしない)。
    pub deprecated: bool,
    /// イベントなどのための特別なリージョンか。
    pub custom: bool,
}
