//! エンドポイントの定義。1 エンドポイント = 1 構造体。
//!
//! 足すときは、Discord の API のまとまりごとのファイルに [`crate::Request`] を実装した
//! 構造体を書き、ここで公開する。

mod gateway;
mod users;

pub use gateway::GetGatewayBot;
pub use users::GetCurrentUser;
