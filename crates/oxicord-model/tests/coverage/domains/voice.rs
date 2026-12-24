//! Voice Gateway: the tables and examples of voice-connections.mdx, the Voice tables of
//! opcodes-and-status-codes.mdx, and the examples of the DAVE whitepaper
//! (spec/dave-protocol/protocol.md).

use oxicord_model::{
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
        "the format of DAVE-encrypted audio frames; \
         covered by the DAVE implementation oxicord-voice uses (davey)",
    );
    r.exclude_table(
        "Voice Packet Structure",
        "the UDP RTP header (binary); covered by oxicord-voice",
    );
    r.exclude_table(
        "IP Discovery",
        "the UDP IP Discovery packet (binary); covered by oxicord-voice",
    );
}

/// The examples of voice-connections.mdx.
fn examples(r: &mut DocsRegistry) {
    // Ones for the main Gateway (in the description of the steps for joining a voice channel)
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
        "an excerpt of Example Voice Ready Payload (fields elided with `...`); checked there",
    );
    r.voice_receive::<VoiceHello>("Example Hello Payload", VoiceOpcode::Hello);
    r.voice_send::<VoiceHeartbeat>("Example Heartbeat Payload since V8");
    r.exclude_example(
        "Example Heartbeat Payload below V8",
        "the shape before version 8 (d is a number); only version 8 is used",
    );
    r.voice_receive::<VoiceHeartbeatAck>(
        "Example Heartbeat ACK Payload since V8",
        VoiceOpcode::HeartbeatAck,
    );
    r.exclude_example(
        "Example Heartbeat ACK Payload below V8",
        "the shape before version 8 (d is a number); only version 8 is used",
    );
    r.voice_send::<SelectProtocol>("Example Select Protocol Payload");
    r.voice_receive::<SessionDescription>(
        "Example Session Description Payload",
        VoiceOpcode::SessionDescription,
    );
    r.fixup(
        |v| v["d"]["secret_key"] = Value::from(vec![0u8; 32]),
        "secret_key in the example is elided as `[ ...251, 100, 11...]` (it is really 32 bytes)",
    );
    r.voice_send::<Speaking>("Example Speaking Payload");
    r.voice_receive::<Speaking>("Example Received Speaking Payload", VoiceOpcode::Speaking);
    r.voice_send::<MediaSinkWants>("Example Media Sink Wants Payload");
    r.voice_send::<VoiceResume>("Example Resume Connection Payload Since V8");
    // The shape before version 8 only lacks seq_ack (it decodes with the same type)
    r.voice_send::<VoiceResume>("Example Resume Connection Payload Before V8");
    r.voice_receive::<VoiceResumed>("Example Resumed Payload", VoiceOpcode::Resumed);
    // A Speaking from the server with a sequence number (seq)
    r.voice_receive::<Speaking>(
        "Example Message With Sequence Number",
        VoiceOpcode::Speaking,
    );
}

/// The examples of the DAVE whitepaper (the headings are opcode names).
fn whitepaper(r: &mut DocsRegistry) {
    r.exclude_example(
        "identify (0)",
        "an excerpt with only the DAVE fields; \
         checked with Example Voice Identify Payload in the Discord docs",
    );
    r.exclude_example(
        "select_protocol_ack (4)",
        "an excerpt with only the DAVE fields; \
         checked with Example Session Description Payload in the Discord docs",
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

/// Checks that the opcodes are known and that whether each is binary and which side sends it
/// match the docs.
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

/// Checks that the close codes are known and that the resume and reconnect decisions match the
/// docs' explanations.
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

/// Checks that the version in use is the "recommended" one.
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

/// Checks that the encryption modes are known and that whether each is deprecated matches the docs.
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

/// Checks that the binary message frame (2-byte sequence number, 1-byte opcode, payload) matches
/// the docs table.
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
    // A message can be written in that layout and read back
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

/// Checks that the whitepaper's opcode sections (`## <name> (<number>)`) are known opcodes and
/// that whether each is JSON or binary matches [`VoiceOpcode::is_binary`].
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
    // 15 of them (identify, select_protocol_ack, clients_connect, client_disconnect, 21-31)
    if seen != 15 {
        problems.push(format!("expected 15 opcode sections, found {seen}"));
    }
    assert!(problems.is_empty(), "\n{}\n", problems.join("\n"));
    // The examples are loaded into DOCS
    assert!(
        DOCS.examples
            .contains_key("dave_protocol_prepare_epoch (24)")
    );
}
