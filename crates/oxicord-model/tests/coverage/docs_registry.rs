//! The mapping from tables and events of the official docs to the Rust types that cover them.
//!
//! In the same way as [`Registry`](crate::registry::Registry) for the `OpenAPI` spec, every table
//! and event in the docs is put into checked, excluded or pending.

use oxicord_model::{
    DispatchEvent, DispatchEventName, GatewayCommand, Known, Opcode, VoiceCommand, VoiceOpcode,
    VoiceServerMessage, WebhookEvent, WebhookEventPayload, WebhookPayloadType,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::docs::{Docs, Mode, Sampler, Table};
use crate::registry::{check_enum_values, check_object};

/// A function that builds a sample JSON value.
pub type SampleFn = fn(&Sampler) -> Result<Value, String>;

/// How to check one table.
pub enum TableCheck {
    /// A field table. Decodes three samples: every field, nulls, and required fields only.
    Object {
        run: fn(&Value) -> Vec<String>,
        decode: fn(&Value) -> Result<(), String>,
        /// The base type for "this type + the table's fields" (a spec type name).
        base: Option<&'static str>,
    },
    /// A value table. Checks that every value decodes as a known value.
    Values(fn(&[Value]) -> Vec<String>),
    /// Any other check (the table is passed as is).
    Rows(fn(&Sampler, &Table) -> Vec<String>),
}

/// How an event is received or sent.
pub enum EventKind {
    /// Dispatch (op 0). The event name is the heading in upper snake case.
    Dispatch,
    /// An opcode other than Dispatch (sent events, Hello and so on).
    Op(Opcode),
}

/// How to check one event.
pub struct EventCheck {
    pub kind: EventKind,
    /// Payload samples (one per shape that can arrive).
    pub payloads: Vec<SampleFn>,
    /// Decodes and encodes with the payload type.
    pub run: fn(&Value) -> Vec<String>,
}

/// A function that fills in what an example elides, with the reason.
pub type Fixup = (fn(&mut Value), &'static str);

/// How to check one example (`json` code block).
pub struct ExampleCheck {
    /// The shape of the example's envelope.
    pub format: ExampleFormat,
    /// Decodes and encodes the payload (`d` or `event.data`) with the type.
    pub run: fn(&Value) -> Vec<String>,
    /// Fills in what the example elides (when the example as is is not a valid value of the type).
    pub fixup: Option<Fixup>,
}

/// The shape of an example's envelope.
pub enum ExampleFormat {
    /// `{ op, d }` of the Gateway and the Voice Gateway.
    Gateway {
        /// The example's `op`.
        op: u8,
        /// Fields besides `op` and `d` allowed in the envelope (`seq` and so on).
        envelope: &'static [&'static str],
        /// For messages from the server, whether to also check that it decodes as a known
        /// [`VoiceServerMessage`].
        voice_server_message: bool,
    },
    /// `{ version, application_id, type, event: { type, timestamp, data } }` of Webhook Events.
    Webhook {
        /// `event.type` (the kind of event).
        event: &'static str,
    },
    /// The type itself, with no envelope (such as `OAuth2` token responses).
    Plain,
}

#[derive(Default)]
pub struct DocsRegistry {
    pub tables: Vec<(&'static str, TableCheck)>,
    pub events: Vec<(&'static str, EventCheck)>,
    pub excluded_tables: Vec<(&'static str, &'static str)>,
    pub excluded_events: Vec<(&'static str, &'static str)>,
    /// Examples (by heading name).
    pub examples: Vec<(&'static str, ExampleCheck)>,
    pub excluded_examples: Vec<(&'static str, &'static str)>,
    /// Samples for links to other docs (not in this repository).
    pub links: Vec<(&'static str, SampleFn)>,
    /// Field samples given directly instead of being built from the type cell (table, field,
    /// function).
    pub overrides: Vec<(&'static str, &'static str, SampleFn)>,
}

fn decode_as<T: DeserializeOwned>(value: &Value) -> Result<(), String> {
    serde_json::from_value::<T>(value.clone())
        .map(|_| ())
        .map_err(|e| e.to_string())
}

impl DocsRegistry {
    /// Covers the field table `table` with the Rust type `T`.
    pub fn object<T: DeserializeOwned + Serialize>(&mut self, table: &'static str) {
        self.tables.push((
            table,
            TableCheck::Object {
                run: check_object::<T>,
                decode: decode_as::<T>,
                base: None,
            },
        ));
    }

    /// Covers "the spec type `base` + the table's fields" (an Extra Fields table) with the Rust
    /// type `T`.
    pub fn extends<T: DeserializeOwned + Serialize>(
        &mut self,
        table: &'static str,
        base: &'static str,
    ) {
        self.tables.push((
            table,
            TableCheck::Object {
                run: check_object::<T>,
                decode: decode_as::<T>,
                base: Some(base),
            },
        ));
    }

    /// Covers the value table `table` with the Rust enum or flags type `T`.
    pub fn values<T: DeserializeOwned + Known>(&mut self, table: &'static str) {
        self.tables
            .push((table, TableCheck::Values(check_enum_values::<T>)));
    }

    /// Checks the table `table` with the function `check`.
    pub fn rows(&mut self, table: &'static str, check: fn(&Sampler, &Table) -> Vec<String>) {
        self.tables.push((table, TableCheck::Rows(check)));
    }

    /// Covers a sent event (its name in the `Send Events` table) with the Rust type `T`.
    /// The opcode is `T::OPCODE`, and it is checked against the `op` of the docs example.
    pub fn send<T: GatewayCommand + DeserializeOwned>(
        &mut self,
        title: &'static str,
        payloads: &[SampleFn],
    ) {
        self.events.push((
            title,
            EventCheck {
                kind: EventKind::Op(T::OPCODE),
                payloads: payloads.to_vec(),
                run: check_object::<T>,
            },
        ));
    }

    /// Covers a received event that is not a Dispatch (Hello and so on) with an opcode and the
    /// Rust type `T`.
    pub fn receive<T: DeserializeOwned + Serialize>(
        &mut self,
        title: &'static str,
        opcode: Opcode,
        payloads: &[SampleFn],
    ) {
        self.events.push((
            title,
            EventCheck {
                kind: EventKind::Op(opcode),
                payloads: payloads.to_vec(),
                run: check_object::<T>,
            },
        ));
    }

    /// Covers a Dispatch event with the payload type `T`.
    /// Also checks that it decodes as a known [`DispatchEvent`].
    pub fn dispatch<T: DeserializeOwned + Serialize>(
        &mut self,
        title: &'static str,
        payloads: &[SampleFn],
    ) {
        self.events.push((
            title,
            EventCheck {
                kind: EventKind::Dispatch,
                payloads: payloads.to_vec(),
                run: check_object::<T>,
            },
        ));
    }

    /// Sets the sample for `url`, a link to other docs.
    pub fn link(&mut self, url: &'static str, sample: SampleFn) {
        self.links.push((url, sample));
    }

    /// Sets the sample for the field `field` of the table `table` (when it cannot be built from
    /// the type cell).
    pub fn sample(&mut self, table: &'static str, field: &'static str, sample: SampleFn) {
        self.overrides.push((table, field, sample));
    }

    /// Covers an example of something sent to the Voice Gateway (heading `title`) with the Rust
    /// type `T`. The opcode is `T::OPCODE`, and it is checked against the example's `op`.
    pub fn voice_send<T: VoiceCommand + DeserializeOwned>(&mut self, title: &'static str) {
        self.examples.push((
            title,
            ExampleCheck {
                format: ExampleFormat::Gateway {
                    op: T::OPCODE.value(),
                    envelope: &[],
                    voice_server_message: false,
                },
                run: check_object::<T>,
                fixup: None,
            },
        ));
    }

    /// Covers an example of something received from the Voice Gateway with an opcode and the Rust
    /// type `T`. Also checks that it decodes as a known [`VoiceServerMessage`].
    /// Received messages may carry a sequence number (`seq`) for Buffered Resume.
    pub fn voice_receive<T: DeserializeOwned + Serialize>(
        &mut self,
        title: &'static str,
        opcode: VoiceOpcode,
    ) {
        self.examples.push((
            title,
            ExampleCheck {
                format: ExampleFormat::Gateway {
                    op: opcode.value(),
                    envelope: &["seq"],
                    voice_server_message: true,
                },
                run: check_object::<T>,
                fixup: None,
            },
        ));
    }

    /// Fills in what the example elides before checking it (applies to the example added last).
    pub fn fixup(&mut self, fixup: fn(&mut Value), reason: &'static str) {
        let (_, check) = self.examples.last_mut().expect("no example to fix up");
        check.fixup = Some((fixup, reason));
    }

    /// Covers an example of the main Gateway (found in the Voice docs) with an opcode and the type
    /// `T`.
    pub fn gateway_example<T: DeserializeOwned + Serialize>(
        &mut self,
        title: &'static str,
        opcode: Opcode,
        envelope: &'static [&'static str],
    ) {
        self.examples.push((
            title,
            ExampleCheck {
                format: ExampleFormat::Gateway {
                    op: opcode.value(),
                    envelope,
                    voice_server_message: false,
                },
                run: check_object::<T>,
                fixup: None,
            },
        ));
    }

    /// Covers a Webhook Events example (heading `title`) with the event kind `event` and the
    /// payload type `T`. Also checks that the envelope decodes as a [`WebhookEventPayload`] and the
    /// payload as a known [`WebhookEvent`].
    pub fn webhook_example<T: DeserializeOwned + Serialize>(
        &mut self,
        title: &'static str,
        event: &'static str,
    ) {
        self.examples.push((
            title,
            ExampleCheck {
                format: ExampleFormat::Webhook { event },
                run: check_object::<T>,
                fixup: None,
            },
        ));
    }

    /// Covers an example with no envelope (heading `title`) with the Rust type `T`.
    pub fn example<T: DeserializeOwned + Serialize>(&mut self, title: &'static str) {
        self.examples.push((
            title,
            ExampleCheck {
                format: ExampleFormat::Plain,
                run: check_object::<T>,
                fixup: None,
            },
        ));
    }

    pub fn exclude_example(&mut self, title: &'static str, reason: &'static str) {
        self.excluded_examples.push((title, reason));
    }

    pub fn exclude_table(&mut self, table: &'static str, reason: &'static str) {
        self.excluded_tables.push((table, reason));
    }

    #[expect(dead_code, reason = "no event is excluded at the moment")]
    pub fn exclude_event(&mut self, title: &'static str, reason: &'static str) {
        self.excluded_events.push((title, reason));
    }

    pub fn table_check(&self, table: &str) -> Option<&TableCheck> {
        self.tables
            .iter()
            .find(|(name, _)| *name == table)
            .map(|(_, check)| check)
    }

    pub fn link_for(&self, url: &str) -> Option<SampleFn> {
        self.links.iter().find(|(u, _)| *u == url).map(|(_, f)| *f)
    }

    pub fn override_for(&self, table: &str, field: &str) -> Option<SampleFn> {
        self.overrides
            .iter()
            .find(|(t, f, _)| *t == table && *f == field)
            .map(|(_, _, s)| *s)
    }

    /// Checks a table.
    pub fn check_table(&self, docs: &Docs, name: &str, check: &TableCheck) -> Vec<String> {
        let Some(table) = docs.tables.get(name) else {
            return vec!["not in the docs".into()];
        };
        match check {
            TableCheck::Object { run, decode, .. } => {
                let mut problems = Vec::new();
                for mode in [Mode::Full, Mode::Nulls, Mode::Required] {
                    let sampler = Sampler {
                        docs,
                        registry: self,
                        mode,
                    };
                    let sample = match sampler.table(name) {
                        Ok(s) => s,
                        Err(e) => {
                            problems.push(format!("cannot make a sample: {e}"));
                            break;
                        }
                    };
                    match mode {
                        Mode::Full => problems.extend(run(&sample)),
                        Mode::Nulls => {
                            if let Err(e) = decode(&sample) {
                                problems.push(format!("fails when nullable fields are null: {e}"));
                            }
                        }
                        Mode::Required => {
                            if let Err(e) = decode(&sample) {
                                problems.push(format!("fails without optional fields: {e}"));
                            }
                        }
                    }
                }
                problems
            }
            TableCheck::Values(run) => {
                let values = table.values();
                if values.is_empty() {
                    return vec!["no values (not a value table?)".into()];
                }
                run(&values)
            }
            TableCheck::Rows(run) => run(
                &Sampler {
                    docs,
                    registry: self,
                    mode: Mode::Full,
                },
                table,
            ),
        }
    }

    /// Checks an event. `url` is the link to the event's heading (used to find the example).
    pub fn check_event(
        &self,
        docs: &Docs,
        title: &str,
        url: &str,
        check: &EventCheck,
    ) -> Vec<String> {
        let mut problems = Vec::new();
        let sampler = Sampler {
            docs,
            registry: self,
            mode: Mode::Full,
        };
        let name = title.to_uppercase().replace(' ', "_");
        if matches!(check.kind, EventKind::Dispatch)
            && !DispatchEventName::from(name.as_str()).is_known()
        {
            problems.push(format!("{name} is not a known DispatchEventName"));
        }
        if check.payloads.is_empty() {
            problems.push("no payload samples".into());
        }
        for payload in &check.payloads {
            let sample = match payload(&sampler) {
                Ok(s) => s,
                Err(e) => {
                    problems.push(format!("cannot make a sample: {e}"));
                    continue;
                }
            };
            problems.extend(self.check_payload(&name, check, &sample));
        }
        // The docs example
        match (docs.example_at(url), &check.kind) {
            (Some(example), EventKind::Op(opcode)) => {
                let op = example.get("op").and_then(Value::as_u64);
                if op != Some(u64::from(opcode.value())) {
                    problems.push(format!(
                        "the example's op is {op:?}, but the type's is {}",
                        opcode.value()
                    ));
                }
                let d = example.get("d").cloned().unwrap_or(Value::Null);
                for p in self.check_payload(&name, check, &d) {
                    problems.push(format!("example: {p}"));
                }
            }
            (Some(example), EventKind::Dispatch) => {
                for p in self.check_payload(&name, check, &example) {
                    problems.push(format!("example: {p}"));
                }
            }
            (None, EventKind::Op(_)) => problems.push("no example with the op code".into()),
            (None, EventKind::Dispatch) => {}
        }
        problems
    }

    /// Checks an example.
    pub fn check_example(docs: &Docs, title: &str, check: &ExampleCheck) -> Vec<String> {
        let Some(example) = docs.examples.get(title) else {
            return vec!["not in the docs".into()];
        };
        let mut example = match example.value() {
            Ok(v) => v,
            Err(e) => return vec![e],
        };
        if let Some((fixup, _)) = check.fixup {
            fixup(&mut example);
        }
        // An example with no envelope may also be an array (a list response)
        if matches!(check.format, ExampleFormat::Plain) {
            return (check.run)(&example);
        }
        let Some(object) = example.as_object() else {
            return vec!["the example is not an object".into()];
        };
        match check.format {
            ExampleFormat::Gateway {
                op,
                envelope,
                voice_server_message,
            } => {
                let mut problems = Vec::new();
                for key in object.keys() {
                    if key != "op" && key != "d" && !envelope.contains(&key.as_str()) {
                        problems.push(format!("unexpected key in the envelope: {key}"));
                    }
                }
                let example_op = object.get("op").and_then(Value::as_u64);
                if example_op != Some(u64::from(op)) {
                    problems.push(format!(
                        "the example's op is {example_op:?}, but the type's is {op}"
                    ));
                }
                let d = object.get("d").cloned().unwrap_or(Value::Null);
                problems.extend((check.run)(&d));
                if voice_server_message {
                    match VoiceServerMessage::from_value(op, d) {
                        Ok(m) if m.is_known() => {}
                        Ok(_) => problems.push("VoiceServerMessage treats it as unknown".into()),
                        Err(e) => problems.push(format!("VoiceServerMessage fails to decode: {e}")),
                    }
                }
                problems
            }
            ExampleFormat::Webhook { event } => Self::check_webhook_example(&example, event, check),
            ExampleFormat::Plain => unreachable!("handled above"),
        }
    }

    /// Checks a Webhook Events example (envelope, event kind and payload).
    fn check_webhook_example(example: &Value, event: &str, check: &ExampleCheck) -> Vec<String> {
        // The envelope holds data as a JSON value, so only fields the envelope does not read
        // are found
        let mut problems: Vec<String> = check_object::<WebhookEventPayload>(example)
            .into_iter()
            .map(|p| format!("envelope: {p}"))
            .collect();
        let payload: WebhookEventPayload = match serde_json::from_value(example.clone()) {
            Ok(p) => p,
            Err(e) => {
                problems.push(format!("envelope fails to decode: {e}"));
                return problems;
            }
        };
        if payload.kind != WebhookPayloadType::Event {
            problems.push(format!("the type is {:?}, not Event", payload.kind));
        }
        let Some(body) = payload.event else {
            problems.push("no event".into());
            return problems;
        };
        if body.kind.as_str() != event {
            problems.push(format!(
                "the event type is {}, not {event}",
                body.kind.as_str()
            ));
        }
        if body.timestamp().is_none() {
            problems.push(format!("cannot read the timestamp {:?}", body.timestamp));
        }
        let data = body.data.clone().unwrap_or(Value::Null);
        problems.extend((check.run)(&data));
        match WebhookEvent::from_value(event, data) {
            Ok(e) if e.is_known() => {}
            Ok(_) => problems.push(format!("WebhookEvent treats {event} as unknown")),
            Err(e) => problems.push(format!("WebhookEvent fails to decode: {e}")),
        }
        problems
    }

    fn check_payload(&self, name: &str, check: &EventCheck, sample: &Value) -> Vec<String> {
        let mut problems = (check.run)(sample);
        if matches!(check.kind, EventKind::Dispatch) {
            match DispatchEvent::from_value(name, sample.clone()) {
                Ok(event) if event.is_known() => {}
                Ok(_) => problems.push(format!("DispatchEvent treats {name} as unknown")),
                Err(e) => problems.push(format!("DispatchEvent fails to decode: {e}")),
            }
        }
        problems
    }
}
