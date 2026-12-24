//! Voice Gateway: voice-connections.mdx の表と例、opcodes-and-status-codes.mdx の Voice の表、
//! DAVE の whitepaper (spec/dave-protocol/protocol.md) の例。

use discord_model::{
    ClientDisconnect, ClientsConnect, DaveBinaryMessage, DaveExecuteTransition,
    DaveMlsInvalidCommitWelcome, DavePrepareEpoch, DavePrepareTransition, DaveTransitionReady,
    EncryptionMode, GatewayVoiceStateUpdate, MediaSinkWants, Opcode, SelectProtocol,
    SessionDescription, Speaking, SpeakingFlags, VOICE_GATEWAY_VERSION, VoiceCloseCode,
    VoiceHeartbeat, VoiceHeartbeatAck, VoiceHello, VoiceIdentify, VoiceOpcode, VoiceReady,
    VoiceResume, VoiceResumed, VoiceServerUpdate,
};
use serde_json::Value;

use crate::docs::{DOCS, Sampler, Table, parse_value};
use crate::docs_registry::DocsRegistry;
use crate::registry::check_enum_values;

pub fn register(r: &mut DocsRegistry) {
    tables(r);
    examples(r);
    whitepaper(r);
}

fn tables(r: &mut DocsRegistry) {
    r.rows("Voice Opcodes", opcodes);
    r.rows("Voice Close Event Codes", close_codes);
    r.rows("Gateway Versions", versions);
    r.rows("Transport Encryption Modes", encryption_modes);
    r.values::<SpeakingFlags>("Speaking");
    r.rows("Binary Websocket Messages", binary_frame);
    r.exclude_table(
        "Payload Format",
        "DAVE で暗号化した音声のフレームの形。discord-voice が使う DAVE の実装 (davey) が受け持つ",
    );
    r.exclude_table(
        "Voice Packet Structure",
        "UDP の RTP の見出し (バイナリ)。discord-voice が受け持つ",
    );
    r.exclude_table(
        "IP Discovery",
        "UDP の IP Discovery のパケット (バイナリ)。discord-voice が受け持つ",
    );
}

/// voice-connections.mdx の例。
fn examples(r: &mut DocsRegistry) {
    // メインの Gateway のもの (VC に入る段取りの説明にある)
    r.gateway_example::<GatewayVoiceStateUpdate>(
        "Gateway Voice State Update Example",
        Opcode::VoiceStateUpdate,
        &[],
    );
    r.gateway_example::<VoiceServerUpdate>(
        "Example Voice Server Update Payload",
        Opcode::Dispatch,
        &["t", "s"],
    );

    r.voice_send::<VoiceIdentify>("Example Voice Identify Payload");
    r.voice_receive::<VoiceReady>("Example Voice Ready Payload", VoiceOpcode::Ready);
    r.exclude_example(
        "Example Ready Payload",
        "Example Voice Ready Payload の抜粋 (`...` で項目を省いている)。そちらで確かめる",
    );
    r.voice_receive::<VoiceHello>("Example Hello Payload", VoiceOpcode::Hello);
    r.voice_send::<VoiceHeartbeat>("Example Heartbeat Payload since V8");
    r.exclude_example(
        "Example Heartbeat Payload below V8",
        "バージョン 8 より前の形 (d が数値)。バージョン 8 だけを使う",
    );
    r.voice_receive::<VoiceHeartbeatAck>(
        "Example Heartbeat ACK Payload since V8",
        VoiceOpcode::HeartbeatAck,
    );
    r.exclude_example(
        "Example Heartbeat ACK Payload below V8",
        "バージョン 8 より前の形 (d が数値)。バージョン 8 だけを使う",
    );
    r.voice_send::<SelectProtocol>("Example Select Protocol Payload");
    r.voice_receive::<SessionDescription>(
        "Example Session Description Payload",
        VoiceOpcode::SessionDescription,
    );
    r.fixup(
        |v| v["d"]["secret_key"] = Value::from(vec![0u8; 32]),
        "例の secret_key は `[ ...251, 100, 11...]` と省略されている (本当は 32 バイト)",
    );
    r.voice_send::<Speaking>("Example Speaking Payload");
    r.voice_receive::<Speaking>("Example Received Speaking Payload", VoiceOpcode::Speaking);
    r.voice_send::<MediaSinkWants>("Example Media Sink Wants Payload");
    r.voice_send::<VoiceResume>("Example Resume Connection Payload Since V8");
    // バージョン 8 より前の形は seq_ack がないだけ (同じ型で読める)
    r.voice_send::<VoiceResume>("Example Resume Connection Payload Before V8");
    r.voice_receive::<VoiceResumed>("Example Resumed Payload", VoiceOpcode::Resumed);
    // サーバーから届く Speaking に、シーケンス番号 (seq) が付いたもの
    r.voice_receive::<Speaking>(
        "Example Message With Sequence Number",
        VoiceOpcode::Speaking,
    );
}

/// DAVE の whitepaper の例 (見出しは op コードの名前)。
fn whitepaper(r: &mut DocsRegistry) {
    r.exclude_example(
        "identify (0)",
        "DAVE の項目だけの抜粋。Discord のドキュメントの Example Voice Identify Payload で確かめる",
    );
    r.exclude_example(
        "select_protocol_ack (4)",
        "DAVE の項目だけの抜粋。Discord のドキュメントの Example Session Description Payload で確かめる",
    );
    r.voice_receive::<ClientsConnect>("clients_connect (11)", VoiceOpcode::ClientsConnect);
    r.voice_receive::<ClientDisconnect>("client_disconnect (13)", VoiceOpcode::ClientDisconnect);
    r.voice_receive::<DavePrepareTransition>(
        "dave_protocol_prepare_transition (21)",
        VoiceOpcode::DavePrepareTransition,
    );
    r.voice_receive::<DaveExecuteTransition>(
        "dave_protocol_execute_transition (22)",
        VoiceOpcode::DaveExecuteTransition,
    );
    r.voice_send::<DaveTransitionReady>("dave_protocol_ready_for_transition (23)");
    r.voice_receive::<DavePrepareEpoch>(
        "dave_protocol_prepare_epoch (24)",
        VoiceOpcode::DavePrepareEpoch,
    );
    r.voice_send::<DaveMlsInvalidCommitWelcome>("dave_mls_invalid_commit_welcome (31)");
}

/// op コードを知っているか、バイナリか・どちらが送るかがドキュメントと同じか。
fn opcodes(_: &Sampler, table: &Table) -> Vec<String> {
    let mut problems = check_enum_values::<VoiceOpcode>(&table.values());
    let (Some(binary), Some(sent_by)) = (table.column("Binary"), table.column("Sent By")) else {
        return vec!["no Binary or Sent By column".into()];
    };
    for (row, value) in table.rows.iter().zip(table.values()) {
        let Some(op) = value.as_u64().and_then(|v| u8::try_from(v).ok()) else {
            continue;
        };
        let op = VoiceOpcode::from(op);
        let expected = !row[binary].trim().is_empty();
        if op.is_binary() != expected {
            problems.push(format!("{}: binary should be {expected}", op.value()));
        }
        let by = &row[sent_by];
        if op.is_sent_by_client() != by.contains("client") {
            problems.push(format!(
                "{}: is_sent_by_client disagrees with {by:?}",
                op.value()
            ));
        }
        if op.is_sent_by_server() != by.contains("server") {
            problems.push(format!(
                "{}: is_sent_by_server disagrees with {by:?}",
                op.value()
            ));
        }
    }
    problems
}

/// close code を知っているか、Resume・繋ぎ直しの判断がドキュメントの説明と同じか。
fn close_codes(_: &Sampler, table: &Table) -> Vec<String> {
    let mut problems = check_enum_values::<VoiceCloseCode>(&table.values());
    let Some(col) = table.column("Explanation") else {
        return vec!["no Explanation column".into()];
    };
    for (row, value) in table.rows.iter().zip(table.values()) {
        let Some(code) = value.as_u64().and_then(|v| u16::try_from(v).ok()) else {
            continue;
        };
        let code = VoiceCloseCode::from(code);
        let text = &row[col];
        let reconnect = !text.contains("Should not reconnect");
        if code.can_reconnect() != reconnect {
            problems.push(format!("{}: reconnect should be {reconnect}", code.value()));
        }
        let resume = text.contains("Try [resuming]");
        if code.can_resume() != resume {
            problems.push(format!("{}: resume should be {resume}", code.value()));
        }
    }
    problems
}

/// 使うバージョンが「recommended」のものか。
fn versions(_: &Sampler, table: &Table) -> Vec<String> {
    let (Some(version), Some(status)) = (table.column("Version"), table.column("Status")) else {
        return vec!["no Version or Status column".into()];
    };
    let recommended: Vec<Value> = table
        .rows
        .iter()
        .filter(|row| row[status] == "recommended")
        .map(|row| parse_value(&row[version]))
        .collect();
    if recommended != [Value::from(VOICE_GATEWAY_VERSION)] {
        return vec![format!(
            "recommended versions are {recommended:?}, but VOICE_GATEWAY_VERSION is {VOICE_GATEWAY_VERSION}"
        )];
    }
    Vec::new()
}

/// 暗号化モードを知っているか、非推奨かどうかがドキュメントと同じか。
fn encryption_modes(_: &Sampler, table: &Table) -> Vec<String> {
    let (Some(key), Some(status)) = (table.column("Key"), table.column("Status")) else {
        return vec!["no Key or Status column".into()];
    };
    let values: Vec<Value> = table
        .rows
        .iter()
        .map(|row| parse_value(&row[key]))
        .collect();
    let mut problems = check_enum_values::<EncryptionMode>(&values);
    for row in &table.rows {
        let mode = EncryptionMode::from(row[key].as_str());
        let deprecated = row[status] == "Deprecated";
        if mode.is_deprecated() != deprecated {
            problems.push(format!("{}: deprecated should be {deprecated}", row[key]));
        }
    }
    problems
}

/// バイナリのメッセージの枠 (シーケンス番号 2 バイト、op コード 1 バイト、中身) が
/// ドキュメントの表と同じか。
fn binary_frame(_: &Sampler, table: &Table) -> Vec<String> {
    let (Some(field), Some(size)) = (table.column("Field"), table.column("Size")) else {
        return vec!["no Field or Size column".into()];
    };
    let layout: Vec<(&str, &str)> = table
        .rows
        .iter()
        .map(|row| (row[field].as_str(), row[size].as_str()))
        .collect();
    let expected = [
        ("Sequence Number", "2 bytes"),
        ("Opcode", "1 bytes"),
        ("Payload", "Variable bytes"),
    ];
    if layout != expected {
        return vec![format!("the layout changed: {layout:?}")];
    }
    // その形で書き、読み戻せる
    let message = DaveBinaryMessage::Welcome {
        transition_id: 2,
        welcome: vec![9, 8, 7],
    };
    let bytes = message.encode_from_server(0x0102);
    let mut problems = Vec::new();
    if bytes[..3] != [0x01, 0x02, VoiceOpcode::DaveMlsWelcome.value()] {
        problems.push(format!("unexpected header: {:?}", &bytes[..3]));
    }
    match DaveBinaryMessage::decode_from_server(&bytes) {
        Ok((0x0102, m)) if m == message => {}
        other => problems.push(format!("does not round-trip: {other:?}")),
    }
    problems
}

/// whitepaper の op コードの節 (`## 名前 (番号)`) が、知っている op コードで、
/// JSON かバイナリかが [`VoiceOpcode::is_binary`] と同じか。
#[test]
fn matches_whitepaper_opcodes() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/dave-protocol/protocol.md"
    );
    let text = std::fs::read_to_string(path).expect("read the whitepaper");
    let section = text
        .split("\n# Voice Gateway Opcodes")
        .nth(1)
        .expect("no Voice Gateway Opcodes section");
    let section = section.split("\n# ").next().unwrap_or(section);
    let mut problems = Vec::new();
    let mut seen = 0;
    for part in section.split("\n## ").skip(1) {
        let title = part.lines().next().unwrap_or_default();
        let Some(op) = title
            .rsplit_once('(')
            .and_then(|(_, n)| n.trim_end_matches(')').parse::<u8>().ok())
        else {
            problems.push(format!("{title}: no opcode"));
            continue;
        };
        seen += 1;
        let op = VoiceOpcode::from(op);
        if matches!(op, VoiceOpcode::Unknown(_)) {
            problems.push(format!("{title}: unknown opcode"));
        }
        let binary = part.contains("uses a binary representation");
        let json = part.contains("uses a JSON text representation");
        if binary == json || op.is_binary() != binary {
            problems.push(format!("{title}: binary should be {binary}"));
        }
    }
    // 15 個 (identify, select_protocol_ack, clients_connect, client_disconnect, 21-31)
    if seen != 15 {
        problems.push(format!("expected 15 opcode sections, found {seen}"));
    }
    assert!(problems.is_empty(), "\n{}\n", problems.join("\n"));
    // 例は DOCS に読みこまれている
    assert!(
        DOCS.examples
            .contains_key("dave_protocol_prepare_epoch (24)")
    );
}
