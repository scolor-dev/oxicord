//! オンボーディング (developers/resources/guild.mdx の Guild Onboarding)。

use serde::{Deserialize, Serialize};

use crate::{
    ChannelId, EmojiId, GuildId, OnboardingPromptId, OnboardingPromptOptionId, PartialEmoji, RoleId,
};

/// サーバーのオンボーディング (`GET` / `PUT /guilds/{id}/onboarding`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Onboarding {
    pub guild_id: GuildId,
    /// オンボーディングと「チャンネル & ロール」に出す質問。
    pub prompts: Vec<OnboardingPrompt>,
    /// メンバーが最初から入るチャンネル。
    pub default_channel_ids: Vec<ChannelId>,
    pub enabled: bool,
    /// 有効にするための条件の数え方 (公式ドキュメントの例にはない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<OnboardingMode>,
}

/// オンボーディングの質問。受け取るときも送るときも同じ型。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnboardingPrompt {
    pub id: OnboardingPromptId,
    /// 送るとき省くと `MULTIPLE_CHOICE`。
    #[serde(rename = "type")]
    pub kind: OnboardingPromptType,
    /// 選択肢 (送るときは 1-50 個)。
    pub options: Vec<OnboardingPromptOption>,
    /// 題 (送るときは 1-100 文字)。
    pub title: String,
    /// 1 つだけ選べるか。
    #[serde(default)]
    pub single_select: bool,
    /// オンボーディングを終える前に答えが要るか。
    #[serde(default)]
    pub required: bool,
    /// オンボーディングに出すか (`false` なら「チャンネル & ロール」にだけ出す)。
    #[serde(default)]
    pub in_onboarding: bool,
}

/// オンボーディングの質問の選択肢。受け取るときも送るときも同じ型。
///
/// 受け取るときは絵文字が `emoji` に入る。送るときは `emoji_id`, `emoji_name`,
/// `emoji_animated` を使う。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct OnboardingPromptOption {
    /// 受け取るときは必ずある。新しい選択肢を送るときは省く。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<OnboardingPromptOptionId>,
    /// 題 (送るときは 1-50 文字)。
    pub title: String,
    /// 説明 (送るときは 100 文字まで)。
    pub description: Option<String>,
    /// 絵文字 (受け取るとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PartialEmoji>,
    /// カスタム絵文字 (送るとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji_id: Option<EmojiId>,
    /// Unicode の絵文字、またはカスタム絵文字の名前 (送るとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji_name: Option<String>,
    /// 動く絵文字か (送るとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji_animated: Option<bool>,
    /// 選んだ人に付けるロール (50 個まで)。
    #[serde(default)]
    pub role_ids: Vec<RoleId>,
    /// 選んだ人を入れるチャンネル (50 個まで)。
    #[serde(default)]
    pub channel_ids: Vec<ChannelId>,
}

/// オンボーディングを変える (`PUT /guilds/{id}/onboarding`)。入れなかった項目はそのまま。
///
/// 有効にするには、既定のチャンネルが 7 つ以上要り、そのうち 5 つ以上で @everyone が
/// メッセージを送れなければならない。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditOnboarding {
    /// 質問 (15 個まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompts: Option<Vec<OnboardingPrompt>>,
    /// メンバーが最初から入るチャンネル (500 個まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_channel_ids: Option<Vec<ChannelId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<OnboardingMode>,
}

int_enum! {
    /// オンボーディングを有効にするための条件の数え方。
    pub enum OnboardingMode: u8 {
        /// 既定のチャンネルだけを数える。
        OnboardingDefault = 0,
        /// 既定のチャンネルと質問を数える。
        OnboardingAdvanced = 1,
    }
}

int_enum! {
    /// オンボーディングの質問の形。
    pub enum OnboardingPromptType: u8 {
        /// 選択肢を並べる。
        MultipleChoice = 0,
        /// ドロップダウン。
        Dropdown = 1,
    }
}
