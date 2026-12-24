//! 公式ドキュメントの表・イベントと、それを受け持つ Rust の型の対応表。
//!
//! 仕様 (`OpenAPI`) の [`Registry`](crate::registry::Registry) と同じ考え方で、
//! ドキュメントのすべての表とイベントを「受け持ち済み・除外・未着手」のどれかに入れる。

use oxicord_model::{
    DispatchEvent, DispatchEventName, GatewayCommand, Known, Opcode, VoiceCommand, VoiceOpcode,
    VoiceServerMessage, WebhookEvent, WebhookEventPayload, WebhookPayloadType,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::docs::{Docs, Mode, Sampler, Table};
use crate::registry::{check_enum_values, check_object};

/// サンプルの JSON を作る関数。
pub type SampleFn = fn(&Sampler) -> Result<Value, String>;

/// 1 つの表の確かめ方。
pub enum TableCheck {
    /// 項目の表。全項目・null・必須の項目だけの 3 通りのサンプルを読む。
    Object {
        run: fn(&Value) -> Vec<String>,
        decode: fn(&Value) -> Result<(), String>,
        /// 「この型 + 表の項目」のときの元の型 (仕様の型の名前)。
        base: Option<&'static str>,
    },
    /// 値の表。すべての値を、知っている値として読めるか。
    Values(fn(&[Value]) -> Vec<String>),
    /// それ以外の確かめ方 (表をそのまま渡す)。
    Rows(fn(&Sampler, &Table) -> Vec<String>),
}

/// どのように届く・送るイベントか。
pub enum EventKind {
    /// Dispatch (op 0)。イベント名は見出しを大文字のスネークケースにしたもの。
    Dispatch,
    /// Dispatch 以外の op コード (送るもの・Hello など)。
    Op(Opcode),
}

/// 1 つのイベントの確かめ方。
pub struct EventCheck {
    pub kind: EventKind,
    /// 中身のサンプル (届きうる形ごと)。
    pub payloads: Vec<SampleFn>,
    /// 中身の型で読み書きする。
    pub run: fn(&Value) -> Vec<String>,
}

/// 例が省略しているところを埋める関数と、その理由。
pub type Fixup = (fn(&mut Value), &'static str);

/// 1 つの例 (`json` のコードブロック) の確かめ方。
pub struct ExampleCheck {
    /// 例の封筒の形。
    pub format: ExampleFormat,
    /// 中身 (`d` か `event.data`) を型で読み書きする。
    pub run: fn(&Value) -> Vec<String>,
    /// 例が省略しているところを埋める (例のままでは型として正しくないとき)。
    pub fixup: Option<Fixup>,
}

/// 例の封筒の形。
pub enum ExampleFormat {
    /// Gateway・Voice Gateway の `{ op, d }`。
    Gateway {
        /// 例の `op`。
        op: u8,
        /// `op` と `d` のほかに、封筒にあってよい項目 (`seq` など)。
        envelope: &'static [&'static str],
        /// サーバーから届くものなら、[`VoiceServerMessage`] でも知っているものとして読めるか。
        voice_server_message: bool,
    },
    /// Webhook Events の `{ version, application_id, type, event: { type, timestamp, data } }`。
    Webhook {
        /// `event.type` (イベントの種類)。
        event: &'static str,
    },
    /// 封筒のない、型そのもの (`OAuth2` のトークンの応答など)。
    Plain,
}

#[derive(Default)]
pub struct DocsRegistry {
    pub tables: Vec<(&'static str, TableCheck)>,
    pub events: Vec<(&'static str, EventCheck)>,
    pub excluded_tables: Vec<(&'static str, &'static str)>,
    pub excluded_events: Vec<(&'static str, &'static str)>,
    /// 例 (見出しの名前で)。
    pub examples: Vec<(&'static str, ExampleCheck)>,
    pub excluded_examples: Vec<(&'static str, &'static str)>,
    /// ほかのドキュメント (このリポジトリにないもの) へのリンクのサンプル。
    pub links: Vec<(&'static str, SampleFn)>,
    /// 表の項目のサンプルを、型の欄から作らずに決めるもの (表, 項目, 関数)。
    pub overrides: Vec<(&'static str, &'static str, SampleFn)>,
}

fn decode_as<T: DeserializeOwned>(value: &Value) -> Result<(), String> {
    serde_json::from_value::<T>(value.clone())
        .map(|_| ())
        .map_err(|e| e.to_string())
}

impl DocsRegistry {
    /// 項目の表 `table` を、Rust の型 `T` で受け持つ。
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

    /// 「仕様の型 `base` + 表の項目」(Extra Fields の表) を、Rust の型 `T` で受け持つ。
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

    /// 値の表 `table` を、Rust の列挙・フラグ `T` で受け持つ。
    pub fn values<T: DeserializeOwned + Known>(&mut self, table: &'static str) {
        self.tables
            .push((table, TableCheck::Values(check_enum_values::<T>)));
    }

    /// 表 `table` を、関数 `check` で確かめる。
    pub fn rows(&mut self, table: &'static str, check: fn(&Sampler, &Table) -> Vec<String>) {
        self.tables.push((table, TableCheck::Rows(check)));
    }

    /// 送るイベント (`Send Events` の表の名前) を、Rust の型 `T` で受け持つ。
    /// op コードは `T::OPCODE` で、ドキュメントの例の `op` と同じか確かめる。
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

    /// Dispatch でない受け取るイベント (Hello など) を、op コードと Rust の型 `T` で受け持つ。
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

    /// Dispatch のイベントを、中身の型 `T` で受け持つ。
    /// [`DispatchEvent`] でも、知っているイベントとして読めるか確かめる。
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

    /// ほかのドキュメントへのリンク `url` のサンプルを決める。
    pub fn link(&mut self, url: &'static str, sample: SampleFn) {
        self.links.push((url, sample));
    }

    /// 表 `table` の項目 `field` のサンプルを決める (型の欄から作れないとき)。
    pub fn sample(&mut self, table: &'static str, field: &'static str, sample: SampleFn) {
        self.overrides.push((table, field, sample));
    }

    /// Voice Gateway に送るものの例 (見出し `title`) を、Rust の型 `T` で受け持つ。
    /// op コードは `T::OPCODE` で、例の `op` と同じか確かめる。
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

    /// Voice Gateway から届くものの例を、op コードと Rust の型 `T` で受け持つ。
    /// [`VoiceServerMessage`] でも、知っているものとして読めるか確かめる。
    /// 届くものには、Buffered Resume のためのシーケンス番号 (`seq`) が付きうる。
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

    /// 例が省略しているところを埋めてから確かめる (直前に足した例に付ける)。
    pub fn fixup(&mut self, fixup: fn(&mut Value), reason: &'static str) {
        let (_, check) = self.examples.last_mut().expect("no example to fix up");
        check.fixup = Some((fixup, reason));
    }

    /// メインの Gateway のものの例 (Voice のドキュメントにあるもの) を、op コードと型 `T` で受け持つ。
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

    /// Webhook Events の例 (見出し `title`) を、イベントの種類 `event` と中身の型 `T` で受け持つ。
    /// 封筒を [`WebhookEventPayload`] で、中身を [`WebhookEvent`] でも知っているものとして読めるか確かめる。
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

    /// 封筒のない例 (見出し `title`) を、Rust の型 `T` で受け持つ。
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

    #[expect(dead_code, reason = "いまは除外するイベントがない")]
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

    /// 表を確かめる。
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

    /// イベントを確かめる。`url` はイベントの見出しへのリンク (例を探すのに使う)。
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
        // ドキュメントの例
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

    /// 例を確かめる。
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
        // 封筒のない例は、配列 (一覧の応答) でもよい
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

    /// Webhook Events の例を確かめる (封筒・イベントの種類・中身)。
    fn check_webhook_example(example: &Value, event: &str, check: &ExampleCheck) -> Vec<String> {
        // 封筒は data を JSON の値で持つので、封筒の読み落としだけが見つかる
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
