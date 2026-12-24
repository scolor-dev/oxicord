//! 開発者のチーム。
//!
//! 項目と値は公式の仕様と公式ドキュメント (developers/topics/teams.mdx) から。

use serde::{Deserialize, Serialize};

use crate::{TeamId, User, UserId};

/// チーム (アプリの `team` で届く)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Team {
    pub id: TeamId,
    /// アイコンの画像のハッシュ。
    pub icon: Option<String>,
    pub name: String,
    /// 持ち主 (持ち主の役割は `TeamMember::role` には出ない)。
    pub owner_user_id: UserId,
    pub members: Vec<TeamMember>,
}

/// チームのメンバー。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamMember {
    /// メンバーのユーザー (一部の項目だけ)。
    pub user: User,
    pub team_id: TeamId,
    /// 招待中か、参加済みか。
    pub membership_state: TeamMembershipState,
    /// 役割 (公式ドキュメントの例にはないので、省かれても読めるようにする)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<TeamMemberRole>,
    /// 権限 (いつも `["*"]`。公式ドキュメントの例にだけある古い項目)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permissions: Vec<String>,
}

int_enum! {
    /// チームへの参加の状態。
    pub enum TeamMembershipState: u8 {
        /// 招待されている。
        Invited = 1,
        /// 招待を受けた。
        Accepted = 2,
    }
}

str_enum! {
    /// チームのメンバーの役割 (持ち主はここに出ず、`Team::owner_user_id` で分かる)。
    pub enum TeamMemberRole {
        /// 管理者 (チームやアプリを消すなどの取り返しのつかない操作以外はできる)。
        Admin = "admin",
        /// 開発者 (アプリの秘密の情報を見たり、限られた設定を変えたりできる)。
        Developer = "developer",
        /// 読むだけ。
        ReadOnly = "read_only",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // 公式ドキュメントの Application の例の `team` (`role` は足した)
        let team: Team = serde_json::from_str(
            r#"{
              "name": "A team",
              "icon": "dd9b7dcfdf5351b9c3de0fe167bacbe1",
              "id": "531992624043786253",
              "owner_user_id": "511972282709709995",
              "members": [
                {
                  "membership_state": 2,
                  "permissions": ["*"],
                  "team_id": "531992624043786253",
                  "role": "admin",
                  "user": {
                    "avatar": "d9e261cd35999608eb7e3de1fae3688b",
                    "discriminator": "0001",
                    "id": "511972282709709995",
                    "username": "Mr Owner"
                  }
                },
                {
                  "membership_state": 1,
                  "team_id": "531992624043786253",
                  "role": "read_only",
                  "user": {"avatar": null, "discriminator": "0", "id": "2", "username": "invited"}
                }
              ]
            }"#,
        )
        .unwrap();
        assert_eq!(team.id, TeamId::new(531_992_624_043_786_253));
        assert_eq!(team.members.len(), 2);
        let owner = &team.members[0];
        assert_eq!(owner.membership_state, TeamMembershipState::Accepted);
        assert_eq!(owner.role, Some(TeamMemberRole::Admin));
        assert_eq!(owner.permissions, vec!["*".to_owned()]);
        assert_eq!(owner.user.id, team.owner_user_id);
        assert_eq!(
            team.members[1].membership_state,
            TeamMembershipState::Invited
        );
        assert_eq!(team.members[1].role, Some(TeamMemberRole::ReadOnly));
    }
}
