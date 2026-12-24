//! サーバーのイベント (developers/resources/guild-scheduled-event.mdx)。
//!
//! 仕様は開催場所の種類 (外部・ステージ・ボイス) ごとに型を分けているが、違うのは
//! `entity_metadata` の中身だけなので、1 つの型にまとめた。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ChannelId, GenericId, GuildId, Member, Nullable, ScheduledEventExceptionId, ScheduledEventId,
    Timestamp, User, UserId,
};

/// サーバーのイベント。
///
/// `GET /guilds/{id}/scheduled-events` など、招待の `guild_scheduled_event`、監査ログ、
/// Gateway の `GUILD_SCHEDULED_EVENT_*` で届く。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledEvent {
    pub id: ScheduledEventId,
    pub guild_id: GuildId,
    /// 開くチャンネル (`EXTERNAL` なら null)。
    pub channel_id: Option<ChannelId>,
    /// 作った人 (2021-10-25 より前に作られたイベントは null)。
    pub creator_id: Option<UserId>,
    /// 名前 (1-100 文字)。
    pub name: String,
    /// 説明 (1-1000 文字)。
    pub description: Option<String>,
    pub scheduled_start_time: Timestamp,
    /// 終わる時刻 (`EXTERNAL` なら必ずある)。
    pub scheduled_end_time: Option<Timestamp>,
    pub privacy_level: ScheduledEventPrivacyLevel,
    pub status: ScheduledEventStatus,
    /// 開催場所の種類。
    pub entity_type: ScheduledEventEntityType,
    /// 開催場所に結びついたもの (ステージのインスタンスなど)。
    pub entity_id: Option<GenericId>,
    /// 開催場所の情報 (`EXTERNAL` のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_metadata: Option<ScheduledEventEntityMetadata>,
    /// 作った人。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator: Option<User>,
    /// 興味ありにした人の数 (`with_user_count=true` のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_count: Option<u32>,
    /// カバー画像のハッシュ。
    pub image: Option<String>,
    /// 繰り返し方。
    pub recurrence_rule: Option<RecurrenceRule>,
    /// 自分の出欠 (仕様にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_rsvp: Option<ScheduledEventUser>,
    /// 繰り返すイベントの、回ごとの例外 (仕様にだけある)。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guild_scheduled_event_exceptions: Vec<ScheduledEventException>,
}

/// イベントの開催場所の情報。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ScheduledEventEntityMetadata {
    /// 場所 (1-100 文字。`EXTERNAL` のときは要る)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
}

/// イベントの繰り返し方 (iCalendar の RRULE の一部)。受け取るときも送るときも同じ型。
///
/// 今は次の制限がある (公式ドキュメントの System limitations)。
/// - `count`, `end`, `by_year_day` は送れない。
/// - `by_weekday`、`by_n_weekday`、`by_month` + `by_month_day` は同時に使えない。
/// - `by_weekday` は `DAILY` と `WEEKLY` だけ。`WEEKLY` では 1 つだけ。`DAILY` では決まった組
///   (月-金, 火-土, 日-木, 金土, 土日, 日月) だけ。
/// - `by_n_weekday` は `MONTHLY` だけで、1 つだけ。
/// - `by_month` と `by_month_day` は `YEARLY` だけで、両方とも 1 つずつ要る。
/// - `interval` は `WEEKLY` のときだけ 2 にできる (隔週)。ほかは 1。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecurrenceRule {
    /// 繰り返しの始まり。
    pub start: Timestamp,
    /// 繰り返しの終わり (送れない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<Timestamp>,
    pub frequency: RecurrenceFrequency,
    /// 間隔 (`frequency` の単位)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<u32>,
    /// 曜日 (7 個まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_weekday: Option<Vec<RecurrenceWeekday>>,
    /// 第 n 週の曜日 (7 個まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_n_weekday: Option<Vec<RecurrenceNWeekday>>,
    /// 月 (12 個まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_month: Option<Vec<RecurrenceMonth>>,
    /// 日 (-1-31)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_month_day: Option<Vec<i8>>,
    /// 年の何日目か (-1-365。送れない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_year_day: Option<Vec<i16>>,
    /// 繰り返す回数 (送れない)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
}

/// 第 n 週の曜日。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecurrenceNWeekday {
    /// 何週目か (1-5)。
    pub n: u8,
    pub day: RecurrenceWeekday,
}

int_enum! {
    /// 繰り返しの単位。
    pub enum RecurrenceFrequency: u8 {
        Yearly = 0,
        Monthly = 1,
        Weekly = 2,
        Daily = 3,
    }
}

int_enum! {
    /// 曜日。
    pub enum RecurrenceWeekday: u8 {
        Monday = 0,
        Tuesday = 1,
        Wednesday = 2,
        Thursday = 3,
        Friday = 4,
        Saturday = 5,
        Sunday = 6,
    }
}

int_enum! {
    /// 月。
    pub enum RecurrenceMonth: u8 {
        January = 1,
        February = 2,
        March = 3,
        April = 4,
        May = 5,
        June = 6,
        July = 7,
        August = 8,
        September = 9,
        October = 10,
        November = 11,
        December = 12,
    }
}

int_enum! {
    /// イベントを見られる人。
    pub enum ScheduledEventPrivacyLevel: u8 {
        /// サーバーのメンバーだけ。
        GuildOnly = 2,
    }
}

int_enum! {
    /// イベントの状態。`COMPLETED` と `CANCELED` になったら、もう変えられない。
    ///
    /// 変えられるのは `SCHEDULED` → `ACTIVE` → `COMPLETED` と、`SCHEDULED` → `CANCELED` だけ。
    pub enum ScheduledEventStatus: u8 {
        Scheduled = 1,
        Active = 2,
        Completed = 3,
        Canceled = 4,
    }
}

int_enum! {
    /// イベントの開催場所の種類。
    pub enum ScheduledEventEntityType: u8 {
        /// なし (仕様にだけある)。
        None = 0,
        /// ステージチャンネル。
        StageInstance = 1,
        /// ボイスチャンネル。
        Voice = 2,
        /// Discord の外。
        External = 3,
    }
}

/// イベントに興味ありにした人
/// (`GET /guilds/{id}/scheduled-events/{id}/users` の要素、イベントの `user_rsvp`)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledEventUser {
    pub guild_scheduled_event_id: ScheduledEventId,
    /// 繰り返すイベントの、特定の回 (仕様にだけある)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_scheduled_event_exception_id: Option<ScheduledEventExceptionId>,
    pub user_id: UserId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
    /// メンバーの情報 (`with_member=true` のとき)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<Member>,
    /// 興味ありか (仕様にだけある)。
    pub response: ScheduledEventRsvp,
}

int_enum! {
    /// イベントへの出欠 (仕様にだけある)。
    pub enum ScheduledEventRsvp: u8 {
        /// 興味なし。
        Uninterested = 0,
        /// 興味あり。
        Interested = 1,
    }
}

/// 興味ありにした人の数 (`GET /guilds/{id}/scheduled-events/{id}/users/counts`。仕様にだけある)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledEventUserCounts {
    /// イベント全体の数。
    pub guild_scheduled_event_count: u32,
    /// 回ごとの数。
    #[serde(default)]
    pub guild_scheduled_event_exception_counts: BTreeMap<ScheduledEventExceptionId, u32>,
}

/// 繰り返すイベントの、1 回分の変更・取り消し (仕様にだけある)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledEventException {
    pub event_id: ScheduledEventId,
    pub event_exception_id: ScheduledEventExceptionId,
    /// この回の始まる時刻。
    pub scheduled_start_time: Option<Timestamp>,
    /// この回の終わる時刻。
    pub scheduled_end_time: Option<Timestamp>,
    /// この回を取り消したか。
    pub is_canceled: bool,
}

/// 繰り返すイベントの 1 回分を変える・取り消す
/// (`POST /guilds/{id}/scheduled-events/{id}/exceptions`。仕様にだけある)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateScheduledEventException {
    /// どの回か (もとの始まる時刻)。
    pub original_scheduled_start_time: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_start_time: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_end_time: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_canceled: Option<bool>,
}

/// 繰り返すイベントの 1 回分の例外を変える
/// (`PATCH /guilds/{id}/scheduled-events/{id}/exceptions/{id}`。仕様にだけある)。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditScheduledEventException {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_start_time: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_end_time: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_canceled: Option<bool>,
}

/// イベントを作る (`POST /guilds/{id}/scheduled-events`)。
///
/// 開催場所の種類ごとの決まり:
///
/// | `entity_type` | `channel_id` | `entity_metadata` | `scheduled_end_time` |
/// |-|-|-|-|
/// | `STAGE_INSTANCE` | 要る | 入れない | 任意 |
/// | `VOICE` | 要る | 入れない | 任意 |
/// | `EXTERNAL` | 入れない | `location` が要る | 要る |
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateScheduledEvent {
    /// 名前 (100 文字まで)。
    pub name: String,
    pub privacy_level: ScheduledEventPrivacyLevel,
    pub scheduled_start_time: Timestamp,
    pub entity_type: ScheduledEventEntityType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_metadata: Option<ScheduledEventEntityMetadata>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_end_time: Option<Timestamp>,
    /// 説明 (1000 文字まで)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// カバー画像 (data URI)。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurrence_rule: Option<RecurrenceRule>,
}

/// イベントを変える (`PATCH /guilds/{id}/scheduled-events/{id}`)。入れなかった項目はそのまま。
///
/// 始める・終えるときは `status` を変える。`EXTERNAL` に変えるときは、`channel_id` に null、
/// `entity_metadata` に `location`、`scheduled_end_time` を入れる。
/// `EXTERNAL` でないイベントの `entity_metadata` は無視される。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditScheduledEvent {
    /// 開くチャンネル (`EXTERNAL` に変えるときは null)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub channel_id: Nullable<ChannelId>,
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub entity_metadata: Nullable<ScheduledEventEntityMetadata>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy_level: Option<ScheduledEventPrivacyLevel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_start_time: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_end_time: Option<Timestamp>,
    /// 説明 (null で消す)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub description: Nullable<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<ScheduledEventEntityType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ScheduledEventStatus>,
    /// カバー画像 (data URI。null で消す)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub image: Nullable<String>,
    /// 繰り返し方 (null で繰り返さなくする)。
    #[serde(default, skip_serializing_if = "Nullable::is_absent")]
    pub recurrence_rule: Nullable<RecurrenceRule>,
}
