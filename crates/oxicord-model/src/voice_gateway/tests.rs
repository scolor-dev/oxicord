//! Voice Gateway payloads (JSON and binary) can be read and written in the form that is sent.

use serde_json::json;

use super::*;
use crate::{Known, UserId};

/// Reads bytes assembled by hand exactly per the whitepaper format, and writes them back to the same bytes.
#[test]
fn round_trips_binary_messages_from_the_server() {
    let cases: Vec<(Vec<u8>, DaveBinaryMessage)> = vec![
        (
            // seq=1, op=25, ExternalSender (the signature public key and credential; contents kept as is)
            vec![0x00, 0x01, 25, 0x02, 0xaa, 0xbb, 0x00, 0x01, 0x01, 0x09],
            DaveBinaryMessage::ExternalSender(vec![0x02, 0xaa, 0xbb, 0x00, 0x01, 0x01, 0x09]),
        ),
        (
            // seq=0x0102, op=27, append(0), the list of proposals
            vec![0x01, 0x02, 27, 0x00, 0x03, 0x01, 0x02, 0x03],
            DaveBinaryMessage::Proposals {
                operation: ProposalsOperation::Append,
                proposals: vec![0x03, 0x01, 0x02, 0x03],
            },
        ),
        (
            // revoke(1)
            vec![0x00, 0x05, 27, 0x01, 0x01, 0xff],
            DaveBinaryMessage::Proposals {
                operation: ProposalsOperation::Revoke,
                proposals: vec![0x01, 0xff],
            },
        ),
        (
            // seq=7, op=29, transition_id=0x0a0b, a commit
            vec![0x00, 0x07, 29, 0x0a, 0x0b, 0xde, 0xad],
            DaveBinaryMessage::AnnounceCommitTransition {
                transition_id: 0x0a0b,
                commit: vec![0xde, 0xad],
            },
        ),
        (
            // seq=8, op=30, transition_id=3, a welcome
            vec![0x00, 0x08, 30, 0x00, 0x03, 0xbe, 0xef],
            DaveBinaryMessage::Welcome {
                transition_id: 3,
                welcome: vec![0xbe, 0xef],
            },
        ),
    ];
    for (bytes, expected) in cases {
        let seq = u16::from_be_bytes([bytes[0], bytes[1]]);
        let (got_seq, message) = DaveBinaryMessage::decode_from_server(&bytes).unwrap();
        assert_eq!(got_seq, seq);
        assert_eq!(message, expected);
        assert_eq!(message.encode_from_server(seq), bytes);
        assert!(message.opcode().is_binary());
    }
}

#[test]
fn encodes_binary_messages_to_the_server_without_seq() {
    let key_package = DaveBinaryMessage::KeyPackage(vec![0x00, 0x01, 0x02]);
    assert_eq!(key_package.encode_to_server(), vec![26, 0x00, 0x01, 0x02]);
    let commit = DaveBinaryMessage::CommitWelcome(vec![0x10, 0x20]);
    let bytes = commit.encode_to_server();
    assert_eq!(bytes, vec![28, 0x10, 0x20]);
    assert_eq!(
        DaveBinaryMessage::decode_from_client(&bytes).unwrap(),
        commit
    );
}

#[test]
fn rejects_broken_binary_messages() {
    assert_eq!(
        DaveBinaryMessage::decode_from_server(&[0x00]),
        Err(BinaryMessageError::TooShort)
    );
    // transition_id is missing
    assert_eq!(
        DaveBinaryMessage::decode_from_server(&[0x00, 0x01, 30, 0x00]),
        Err(BinaryMessageError::TooShort)
    );
    // An opcode sent as JSON
    assert_eq!(
        DaveBinaryMessage::decode_from_server(&[0x00, 0x01, 2]),
        Err(BinaryMessageError::NotBinary(VoiceOpcode::Ready))
    );
    // An opcode only the client sends never arrives from the server
    assert_eq!(
        DaveBinaryMessage::decode_from_server(&[0x00, 0x01, 26, 0x01]),
        Err(BinaryMessageError::WrongDirection(
            VoiceOpcode::DaveMlsKeyPackage
        ))
    );
    assert_eq!(
        DaveBinaryMessage::decode_from_client(&[29, 0x00, 0x01]),
        Err(BinaryMessageError::WrongDirection(
            VoiceOpcode::DaveMlsAnnounceCommitTransition
        ))
    );
}

#[test]
fn hides_binary_bytes_in_debug() {
    let m = DaveBinaryMessage::Welcome {
        transition_id: 1,
        welcome: vec![0x42; 5],
    };
    let shown = format!("{m:?}");
    assert!(shown.contains("<5 bytes>"), "{shown}");
    assert!(!shown.contains("66"), "{shown}");
}

#[test]
fn hides_the_32_byte_secret_key() {
    let key: Vec<u8> = (0..32).collect();
    let d: SessionDescription = serde_json::from_value(json!({
        "mode": "aead_aes256_gcm_rtpsize", "secret_key": key, "dave_protocol_version": 1
    }))
    .unwrap();
    assert_eq!(d.secret_key.expose()[31], 31);
    assert!(!format!("{d:?}").contains("31"));
    // Not read unless it is 32 bytes
    assert!(
        serde_json::from_value::<SessionDescription>(json!({
            "mode": "aead_aes256_gcm_rtpsize", "secret_key": [1, 2, 3]
        }))
        .is_err()
    );
}

#[test]
fn decodes_minus_one_seq_ack_as_none() {
    let h: VoiceHeartbeat = serde_json::from_value(json!({"t": 1, "seq_ack": -1})).unwrap();
    assert_eq!(h.seq_ack, None);
    assert_eq!(serde_json::to_value(h).unwrap(), json!({"t": 1}));
    let h = VoiceHeartbeat {
        t: 2,
        seq_ack: Some(10),
    };
    assert_eq!(
        serde_json::to_value(h).unwrap(),
        json!({"t": 2, "seq_ack": 10})
    );
}

#[test]
fn encodes_media_sink_wants_with_ssrc_keys() {
    let mut wants = MediaSinkWants {
        any: Some(0),
        ..MediaSinkWants::default()
    };
    wants.ssrcs.insert(2, 100);
    let value = serde_json::to_value(&wants).unwrap();
    assert_eq!(value, json!({"any": 0, "2": 100}));
    assert_eq!(
        serde_json::from_value::<MediaSinkWants>(value).unwrap(),
        wants
    );
    assert!(serde_json::from_value::<MediaSinkWants>(json!({"x": 1})).is_err());
}

#[test]
fn encodes_speaking_with_zero_delay() {
    let s = Speaking::new(SpeakingFlags::MICROPHONE, 7);
    assert_eq!(
        serde_json::to_value(s).unwrap(),
        json!({"speaking": 1, "ssrc": 7, "delay": 0})
    );
}

#[test]
fn picks_server_messages_by_opcode() {
    let m = VoiceServerMessage::from_value(
        5,
        json!({"user_id": "104694319306248192", "ssrc": 2, "speaking": 1}),
    )
    .unwrap();
    let VoiceServerMessage::Speaking(s) = &m else {
        panic!("{m:?}");
    };
    assert_eq!(s.user_id, Some(UserId::new(104_694_319_306_248_192)));
    assert!(m.is_known());
    assert_eq!(
        VoiceServerMessage::from_value(9, serde_json::Value::Null).unwrap(),
        VoiceServerMessage::Resumed
    );
    // Opcodes not in the official docs are Unknown
    let m = VoiceServerMessage::from_json(18, r#"{"x":1}"#).unwrap();
    assert!(!m.is_known());
    assert_eq!(m.opcode(), VoiceOpcode::Unknown(18));
    // An error if the opcode is known but the shape differs
    assert!(VoiceServerMessage::from_value(2, json!({"ssrc": "x"})).is_err());
}

#[test]
fn tells_whether_close_codes_allow_resume_and_reconnect() {
    assert!(VoiceCloseCode::VoiceServerCrashed.can_resume());
    assert!(VoiceCloseCode::from(1006).can_resume());
    assert!(!VoiceCloseCode::SessionNoLongerValid.can_resume());
    assert!(VoiceCloseCode::SessionNoLongerValid.can_reconnect());
    for code in [4014, 4021, 4022] {
        assert!(!VoiceCloseCode::from(code).can_reconnect(), "{code}");
    }
}

#[test]
fn knows_opcode_directions() {
    assert!(VoiceOpcode::Speaking.is_sent_by_client() && VoiceOpcode::Speaking.is_sent_by_server());
    assert!(VoiceOpcode::Ready.is_sent_by_server() && !VoiceOpcode::Ready.is_sent_by_client());
    assert!(
        VoiceOpcode::Identify.is_sent_by_client() && !VoiceOpcode::Identify.is_sent_by_server()
    );
    assert!(!VoiceOpcode::Ready.is_binary());
}

#[test]
fn knows_deprecated_encryption_modes() {
    assert!(!EncryptionMode::AeadAes256GcmRtpsize.is_deprecated());
    assert!(!EncryptionMode::AeadXChaCha20Poly1305Rtpsize.is_deprecated());
    assert!(EncryptionMode::XSalsa20Poly1305.is_deprecated());
}
