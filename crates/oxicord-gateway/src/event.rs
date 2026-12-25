//! Received events.
//!
//! Only connection-related events (Ready / Resumed / Disconnected) are typed; other Dispatches are
//! passed as raw JSON in a [`Dispatch`] (payloads received as ETF are converted to JSON too).
//! The consumer turns them into oxicord-model types with [`Dispatch::event`] (picks the type by event name) or
//! [`Dispatch::decode`] (with an explicit type), so unused events are never parsed.

use std::fmt;

use oxicord_model::{DispatchEvent, Ready};
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;

/// An event received from the Gateway.
///
/// Connection-related events (Ready / Resumed / Disconnected) arrive typed; other Dispatches arrive
/// as a [`Dispatch`].
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum GatewayEvent {
    /// A new session started (Identify succeeded).
    Ready(Box<Ready>),
    /// A dropped session was resumed. Missed events have already arrived before this.
    Resumed,
    /// The connection was lost. The Gateway reconnects on its own.
    Disconnected(GatewayDisconnected),
    /// Any other Dispatch (op 0).
    Dispatch(Dispatch),
}

/// Information about a lost connection.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct GatewayDisconnected {
    /// The close code when Discord closed the connection. `None` when we closed it
    /// or the transport was cut.
    pub code: Option<u16>,
    /// Whether the next connection tries Resume. If `false`, the session is new and
    /// events in between are not delivered (starts over from Ready).
    pub resume: bool,
}

/// An untyped Dispatch event. Its debug output omits the raw body.
#[derive(Clone)]
pub struct Dispatch {
    /// The event name (`MESSAGE_CREATE`, etc.).
    pub name: String,
    /// The sequence number.
    pub seq: u64,
    data: Box<RawValue>,
}

impl fmt::Debug for Dispatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Dispatch")
            .field("name", &self.name)
            .field("seq", &self.seq)
            .finish_non_exhaustive()
    }
}

impl Dispatch {
    pub(crate) fn new(name: String, seq: u64, data: Box<RawValue>) -> Self {
        Self { name, seq, data }
    }

    /// Reads the contents, choosing the type by event name. An unknown event name gives
    /// [`DispatchEvent::Unknown`].
    pub fn event(&self) -> serde_json::Result<DispatchEvent> {
        DispatchEvent::from_json(&self.name, self.data.get())
    }

    /// Deserializes the contents into a type.
    pub fn decode<T: DeserializeOwned>(&self) -> serde_json::Result<T> {
        serde_json::from_str(self.data.get())
    }

    /// Returns the raw JSON of the contents.
    ///
    /// When received as ETF ([`Encoding::Etf`](crate::Encoding::Etf)), this is the ETF converted to
    /// JSON. Its shape matches what is received as JSON (integers larger than 2^53 - 1 become
    /// strings, the atom `nil` becomes null). However, key order and number formatting (`1.0` vs. `1`, etc.)
    /// are not guaranteed to be the same.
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
            user_id: oxicord_model::UserId,
        }
        let raw = RawValue::from_string(r#"{"user_id":"5"}"#.into()).unwrap();
        let d = Dispatch::new("TYPING_START".into(), 3, raw);
        assert_eq!(
            d.decode::<Typing>().unwrap().user_id,
            oxicord_model::UserId::new(5)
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
        assert_eq!(typing.user_id, oxicord_model::UserId::new(5));
    }
}
