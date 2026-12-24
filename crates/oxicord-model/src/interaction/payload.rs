//! Received interactions (the Gateway's `INTERACTION_CREATE`, and those arriving at an HTTP endpoint).
//!
//! The `OpenAPI` spec has no type for received interactions, so fields and values are from the official docs
//! (Interaction Object in developers/interactions/receiving-and-responding.mdx and
//! Interaction Response Structure in developers/components/reference.mdx).

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::{
    ApplicationId, AttachmentId, AuthorizingIntegrationOwners, Channel, ChannelId, CommandId,
    CommandOptionType, CommandOptionValue, CommandType, ComponentType, Entitlement, GenericId,
    GuildFeature, GuildId, InteractionContextType, InteractionId, InteractionType, Locale, Member,
    Message, Permissions, Resolved, User,
};

/// An interaction (a command, component, autocomplete, or modal was used).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Interaction {
    pub id: InteractionId,
    /// The app the interaction is for.
    pub application_id: ApplicationId,
    #[serde(rename = "type")]
    pub kind: InteractionType,
    /// Type-specific contents (always present except for `PING`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<InteractionData>,
    /// The guild it was used in (partial).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild: Option<InteractionGuild>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// The channel it was used in (partial).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<Channel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    /// The invoking user's member info (when used in a guild; includes `permissions`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
    /// The invoking user (when used in a DM). In a guild, it is inside `member`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// The token for responding (valid for 15 minutes).
    pub token: InteractionToken,
    /// Always 1.
    #[serde(default)]
    pub version: u8,
    /// For a component (and a modal opened from a component), the message containing that component.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<Message>,
    /// The permissions the app has where it was used.
    #[serde(default)]
    pub app_permissions: Permissions,
    /// The invoking user's locale (except for `PING`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<Locale>,
    /// The guild's locale (when used in a guild).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_locale: Option<Locale>,
    /// The invoking user's entitlements to the app's SKUs (paid apps).
    #[serde(default)]
    pub entitlements: Vec<Entitlement>,
    /// IDs per installation context that authorized the interaction.
    #[serde(default)]
    pub authorizing_integration_owners: AuthorizingIntegrationOwners,
    /// Where it was used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<InteractionContextType>,
    /// The maximum attachment size (bytes).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachment_size_limit: Option<u64>,
}

impl Interaction {
    /// Returns the invoking user (`member.user` in a guild, `user` in a DM).
    #[must_use]
    pub fn author(&self) -> Option<&User> {
        self.member
            .as_ref()
            .and_then(|member| member.user.as_ref())
            .or(self.user.as_ref())
    }
}

secret_string! {
    /// An interaction token.
    ///
    /// Used for responses and follow-up messages. Redacted in `Debug` so it does not appear in logs.
    pub struct InteractionToken;
}

/// The guild an interaction came from (partial).
///
/// The official docs only say "partial". This holds the fields that actually arrive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InteractionGuild {
    pub id: GuildId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<Locale>,
    #[serde(default)]
    pub features: Vec<GuildFeature>,
}

/// Type-specific contents of an interaction.
///
/// Distinguished by JSON shape (a component if `component_type` is present, a modal if `components` is present,
/// otherwise a command if `id` is present).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum InteractionData {
    /// A command (`APPLICATION_COMMAND` and `APPLICATION_COMMAND_AUTOCOMPLETE`).
    Command(CommandData),
    /// A component (`MESSAGE_COMPONENT`).
    Component(ComponentData),
    /// A modal (`MODAL_SUBMIT`).
    ModalSubmit(ModalSubmitData),
    /// A shape not known yet. Holds the received JSON as-is.
    Unknown(Value),
}

impl<'de> Deserialize<'de> for InteractionData {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        fn read<T: serde::de::DeserializeOwned, E: serde::de::Error>(value: Value) -> Result<T, E> {
            T::deserialize(value).map_err(E::custom)
        }

        let value = Value::deserialize(deserializer)?;
        let Some(object) = value.as_object() else {
            return Err(D::Error::custom("interaction data is not an object"));
        };
        Ok(if object.contains_key("component_type") {
            Self::Component(read(value)?)
        } else if object.contains_key("components") {
            Self::ModalSubmit(read(value)?)
        } else if object.contains_key("id") {
            Self::Command(read(value)?)
        } else {
            Self::Unknown(value)
        })
    }
}

/// The contents when a command is used (autocomplete has the same shape).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandData {
    pub id: CommandId,
    /// The command name (the original name, not the localized one).
    pub name: String,
    #[serde(rename = "type")]
    pub kind: CommandType,
    /// Users, roles, channels, and attachments selected in options, and
    /// the targets of user commands and message commands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved: Option<Resolved>,
    /// The entered options. For autocomplete, holds the (partial) values being typed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<CommandDataOption>,
    /// For a guild command, that guild.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,
    /// The target of a user command or message command (a user or message ID).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_id: Option<GenericId>,
    /// The command version (only in the official docs' autocomplete example).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<GenericId>,
}

impl CommandData {
    /// Returns the option being typed for autocomplete (also searches inside subcommands).
    #[must_use]
    pub fn focused(&self) -> Option<&CommandDataOption> {
        fn find(options: &[CommandDataOption]) -> Option<&CommandDataOption> {
            options
                .iter()
                .find_map(|o| if o.focused { Some(o) } else { find(&o.options) })
        }
        find(&self.options)
    }
}

/// An entered option.
///
/// Arguments have `value`; subcommands and subcommand groups have `options`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandDataOption {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: CommandOptionType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<CommandOptionValue>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<CommandDataOption>,
    /// Whether this option is being typed for autocomplete.
    #[serde(default, skip_serializing_if = "crate::serde_helpers::is_false")]
    pub focused: bool,
}

/// The contents when a message component is used.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComponentData {
    /// The component's `custom_id`.
    pub custom_id: String,
    pub component_type: ComponentType,
    /// A number identifying the component.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    /// The values selected in a select menu (option values for string select menus,
    /// IDs otherwise). Always present for select menus.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
    /// The selected users, roles, and channels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved: Option<Resolved>,
}

/// The contents when a modal is submitted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModalSubmitData {
    /// The modal's `custom_id`.
    pub custom_id: String,
    /// The entered values (in the order of the modal's components).
    pub components: Vec<SubmittedComponent>,
    /// The selected users, roles, and channels, and the uploaded files.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved: Option<Resolved>,
}

impl ModalSubmitData {
    /// Returns the component with the given `custom_id` (also searches inside labels and action rows).
    #[must_use]
    pub fn component(&self, custom_id: &str) -> Option<&SubmittedComponent> {
        fn find<'a>(list: &'a [SubmittedComponent], id: &str) -> Option<&'a SubmittedComponent> {
            list.iter().find_map(|c| {
                if c.custom_id.as_deref() == Some(id) {
                    Some(c)
                } else {
                    find(&c.components, id).or_else(|| {
                        c.component
                            .as_deref()
                            .and_then(|inner| find(std::slice::from_ref(inner), id))
                    })
                }
            })
        }
        find(&self.components, custom_id)
    }
}

/// The value of a component submitted in a modal.
///
/// Its shape differs from message components ([`crate::Component`]). Fields present per type:
/// - Action row (`1`): `components`
/// - Text input (`4`): `value` (a string)
/// - Select menus (`3`, `5`-`8`): `values` (option values or IDs), `resolved`
/// - Markdown text (`10`): `id` only
/// - Label (`18`): `component`
/// - File upload (`19`): `values` (attachment IDs; the contents are in `resolved`)
/// - Radio group (`21`): `value` (the selected value as a string; `None` if nothing is selected)
/// - Checkbox group (`22`): `values` (the selected values; empty if none)
/// - Checkbox (`23`): `value` (a boolean)
/// - Color picker (`28`): `value` (an RGB integer; `None` if nothing is selected)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubmittedComponent {
    #[serde(rename = "type")]
    pub kind: ComponentType,
    /// A number identifying the component.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_id: Option<String>,
    /// The entered value (text input, radio group, checkbox, color picker).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<SubmittedValue>,
    /// The selected values (select menus, file upload, checkbox group).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
    /// What was selected in a select menu.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved: Option<Resolved>,
    /// The component inside a label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component: Option<Box<SubmittedComponent>>,
    /// The components inside an action row.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<SubmittedComponent>,
}

impl SubmittedComponent {
    /// Returns the string value (text input, radio group).
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        match &self.value {
            Some(SubmittedValue::String(s)) => Some(s),
            _ => None,
        }
    }

    /// Returns the boolean value (checkbox).
    #[must_use]
    pub const fn checked(&self) -> Option<bool> {
        match self.value {
            Some(SubmittedValue::Boolean(v)) => Some(v),
            _ => None,
        }
    }

    /// Returns the integer value (the RGB of a color picker).
    #[must_use]
    pub const fn integer(&self) -> Option<i64> {
        match self.value {
            Some(SubmittedValue::Integer(v)) => Some(v),
            _ => None,
        }
    }

    /// Returns the IDs of uploaded files (file upload).
    #[must_use]
    pub fn attachment_ids(&self) -> Vec<AttachmentId> {
        self.values
            .iter()
            .filter_map(|v| v.parse::<u64>().ok())
            .map(AttachmentId::new)
            .collect()
    }
}

/// A single value entered in a modal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum SubmittedValue {
    Boolean(bool),
    Integer(i64),
    String(String),
}
