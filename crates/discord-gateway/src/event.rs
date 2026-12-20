//! 受信イベント。
//!
//! 接続まわり (Ready / Resumed / Disconnected) にだけ型を付け、それ以外の Dispatch は
//! 生の JSON のまま [`Dispatch`] で渡す。必要な側が [`Dispatch::decode`] で
//! discord-model の型にする (使わないイベントは解析しない)。

use discord_model::Ready;
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;

#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Event {
    /// 新しいセッションが始まった (Identify が通った)。
    Ready(Box<Ready>),
    /// 切れたセッションを Resume できた。取りこぼしたイベントはこの前に届いている。
    Resumed,
    /// 接続が切れた。Gateway は自分で繋ぎ直す。
    Disconnected(Disconnected),
    /// それ以外の Dispatch (op 0)。
    Dispatch(Dispatch),
}

/// 接続が切れたときの情報。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disconnected {
    /// Discord から閉じられたときの close code。こちらから閉じたときや、
    /// 通信が途切れたときは None。
    pub code: Option<u16>,
    /// 次の接続で Resume を試みるか。false ならセッションは新しくなり、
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

    /// 中身を型にする。
    pub fn decode<T: DeserializeOwned>(&self) -> serde_json::Result<T> {
        serde_json::from_str(self.data.get())
    }

    /// 中身の JSON そのもの。
    #[must_use]
    pub fn raw(&self) -> &str {
        self.data.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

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
}
