use serde::{Deserialize, Serialize};

use crate::Id;

/// Discord のユーザー (必要な項目だけ)。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Id,
    pub username: String,
    /// 表示名。設定していなければ None。
    #[serde(default)]
    pub global_name: Option<String>,
    #[serde(default)]
    pub bot: bool,
}

impl User {
    /// 画面に出す名前。表示名がなければユーザー名。
    pub fn display_name(&self) -> &str {
        self.global_name.as_deref().unwrap_or(&self.username)
    }
}
