//! 受信イベント。
//!
//! 接続まわり (Ready / Resumed / Disconnected) にだけ型を付け、それ以外の Dispatch は
//! 生の JSON のまま [`Dispatch`] で渡す (ETF で受け取ったときも JSON に直してある)。
//! 必要な側が [`Dispatch::event`] (イベント名で型を選ぶ) か [`Dispatch::decode`]
//! (型を指定する) で discord-model の型にする (使わないイベントは解析しない)。

use discord_model::{DispatchEvent, Ready};
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;

/// Gateway から届いたイベント。
///
/// 接続まわりのもの (Ready / Resumed / Disconnected) は型を付けて、ほかの Dispatch は
/// [`Dispatch`] のまま届く。
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum GatewayEvent {
    /// 新しいセッションが始まった (Identify が通った)。
    Ready(Box<Ready>),
    /// 切れたセッションを Resume できた。取りこぼしたイベントはこの前に届いている。
    Resumed,
    /// 接続が切れた。Gateway は自分で繋ぎ直す。
    Disconnected(GatewayDisconnected),
    /// それ以外の Dispatch (op 0)。
    Dispatch(Dispatch),
}

/// 接続が切れたときの情報。
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct GatewayDisconnected {
    /// Discord から閉じられたときの close code。こちらから閉じたときや、
    /// 通信が途切れたときは `None`。
    pub code: Option<u16>,
    /// 次の接続で Resume を試みるか。`false` ならセッションは新しくなり、
    /// その間のイベントは届かない (Ready からやり直し)。
    pub resume: bool,
}

/// 型を付けていない Dispatch イベント。
#[derive(Debug, Clone)]
pub struct Dispatch {
    /// イベント名 (`MESSAGE_CREATE` など)。
    pub name: String,
    /// シーケンス番号。
    pub seq: u64,
    data: Box<RawValue>,
}

impl Dispatch {
    pub(crate) fn new(name: String, seq: u64, data: Box<RawValue>) -> Self {
        Self { name, seq, data }
    }

    /// イベント名で型を選んで、中身を読む。知らないイベント名なら
    /// [`DispatchEvent::Unknown`]。
    pub fn event(&self) -> serde_json::Result<DispatchEvent> {
        DispatchEvent::from_json(&self.name, self.data.get())
    }

    /// 中身を型にする。
    pub fn decode<T: DeserializeOwned>(&self) -> serde_json::Result<T> {
        serde_json::from_str(self.data.get())
    }

    /// 中身の JSON そのもの。
    ///
    /// ETF ([`Encoding::Etf`](crate::Encoding::Etf)) で受け取ったときは、ETF を JSON に
    /// 直したもの。形は JSON で受け取ったときと同じにしてある (2^53 - 1 より大きい整数は
    /// 文字列、atom の `nil` は null)。ただし、キーの並びや数値の書き方 (`1.0` と `1` など)
    /// まで同じとは限らない。
    #[must_use]
    pub fn raw(&self) -> &str {
        self.data.get()
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;

    #[test]
    fn decodes_dispatch_on_demand() {
        #[derive(Deserialize)]
        struct Typing {
            user_id: discord_model::UserId,
        }
        let raw = RawValue::from_string(r#"{"user_id":"5"}"#.into()).unwrap();
        let d = Dispatch::new("TYPING_START".into(), 3, raw);
        assert_eq!(
            d.decode::<Typing>().unwrap().user_id,
            discord_model::UserId::new(5)
        );
        assert_eq!(d.raw(), r#"{"user_id":"5"}"#);
        assert!(d.decode::<Vec<u8>>().is_err());
    }

    #[test]
    fn decodes_dispatch_by_name() {
        let raw = RawValue::from_string(
            r#"{"channel_id":"1","user_id":"5","timestamp":1700000000}"#.into(),
        )
        .unwrap();
        let d = Dispatch::new("TYPING_START".into(), 3, raw);
        let DispatchEvent::TypingStart(typing) = d.event().unwrap() else {
            panic!("not typing start");
        };
        assert_eq!(typing.user_id, discord_model::UserId::new(5));
    }
}
