//! Developer teams.
//!
//! Fields and values are from the `OpenAPI` spec and the official docs (developers/topics/teams.mdx).

use serde::{Deserialize, Serialize};

use crate::{TeamId, User, UserId};

/// A team (arrives as an application's `team`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Team {
    pub id: TeamId,
    /// The icon image hash.
    pub icon: Option<String>,
    pub name: String,
    /// The owner (the owner's role does not appear in `TeamMember::role`).
    pub owner_user_id: UserId,
    pub members: Vec<TeamMember>,
}

/// A team member.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamMember {
    /// The member's user (partial).
    pub user: User,
    pub team_id: TeamId,
    /// Whether invited or joined.
    pub membership_state: TeamMembershipState,
    /// The role (not in the official docs' example, so it may be omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<TeamMemberRole>,
    /// Permissions (always `["*"]`; a legacy field only in the official docs' example).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permissions: Vec<String>,
}

int_enum! {
    /// A team membership state.
    pub enum TeamMembershipState: u8 {
        /// Invited.
        Invited = 1,
        /// Accepted the invite.
        Accepted = 2,
    }
}

str_enum! {
    /// A team member's role (the owner does not appear here; see `Team::owner_user_id`).
    pub enum TeamMemberRole {
        /// Admin (can do everything except irreversible actions such as deleting the team or apps).
        Admin = "admin",
        /// Developer (can view the app's secrets and change limited settings).
        Developer = "developer",
        /// Read-only.
        ReadOnly = "read_only",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_documented_example() {
        // The `team` from the Application example in the official docs (`role` added)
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
