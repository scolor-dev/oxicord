use serde::{Deserialize, Serialize};

use crate::UserId;

/// Discord のユーザー (必要な項目だけ)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    pub id: UserId,
    pub username: String,
    /// 表示名。設定していなければ None。
    pub global_name: Option<String>,
    /// bot かどうか。人のユーザーでは項目ごと省かれることがある。
    #[serde(default)]
    pub bot: bool,
}

impl User {
    /// 画面に出す名前。表示名がなければユーザー名。
    #[must_use]
    pub fn display_name(&self) -> &str {
        self.global_name.as_deref().unwrap_or(&self.username)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_without_global_name() {
        let user: User = serde_json::from_str(r#"{"id":"1","username":"rikka"}"#).unwrap();
        assert_eq!(user.global_name, None);
        assert!(!user.bot);
        assert_eq!(user.display_name(), "rikka");
    }

    #[test]
    fn decodes_null_global_name() {
        let user: User =
            serde_json::from_str(r#"{"id":"1","username":"rikka","global_name":null,"bot":true}"#)
                .unwrap();
        assert_eq!(user.global_name, None);
        assert!(user.bot);
        assert_eq!(user.display_name(), "rikka");
    }

    #[test]
    fn decodes_global_name() {
        let user: User = serde_json::from_str(
            r#"{"id":"1","username":"rikka","global_name":"六花","bot":false}"#,
        )
        .unwrap();
        assert_eq!(user.id, UserId::new(1));
        assert_eq!(user.global_name.as_deref(), Some("六花"));
        assert!(!user.bot);
        assert_eq!(user.display_name(), "六花");
    }
}
