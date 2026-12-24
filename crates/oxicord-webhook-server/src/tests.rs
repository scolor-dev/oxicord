//! Tests for signature verification, typing and response building. Signs with a test key, playing
//! Discord's role.

use ed25519_dalek::{Signer, SigningKey};
use oxicord_model::{
    InteractionData, InteractionResponse, InteractionType, Known, WebhookEvent, WebhookEventType,
};
use serde_json::{Value, json};

use crate::{
    InteractionRequest, KeyError, Rejection, Response, SignatureHeaders, Verifier, VerifyError,
    WebhookRequest,
};

/// The test app's private key (the side Discord holds).
pub(crate) fn signing_key() -> SigningKey {
    SigningKey::from_bytes(&[7; 32])
}

/// The test app's public key (hex).
pub(crate) fn public_key_hex() -> String {
    hex(signing_key().verifying_key().as_bytes())
}

pub(crate) fn verifier() -> Verifier {
    Verifier::new(&public_key_hex()).unwrap()
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Signs the concatenation of the time and the body, as Discord does (the signature is hex).
pub(crate) fn sign(timestamp: &str, body: &[u8]) -> String {
    let mut message = timestamp.as_bytes().to_vec();
    message.extend_from_slice(body);
    hex(&signing_key().sign(&message).to_bytes())
}

pub(crate) const TIMESTAMP: &str = "1735689600";

/// The body of a command interaction.
pub(crate) fn command_body() -> Vec<u8> {
    serde_json::to_vec(&json!({
        "id": "100",
        "application_id": "200",
        "type": 2,
        "token": "interaction-token",
        "version": 1,
        "data": {"id": "300", "name": "ping", "type": 1},
        "channel_id": "400",
        "user": {"id": "500", "username": "a", "discriminator": "0", "global_name": null, "avatar": null},
        "locale": "ja"
    }))
    .unwrap()
}

/// The body of a `PING` interaction (what Discord sends).
pub(crate) fn ping_body() -> Vec<u8> {
    br#"{"app_permissions":"0","application_id":"200","entitlements":[],"id":"100","token":"t","type":1,"user":{"avatar":null,"discriminator":"0","global_name":null,"id":"500","username":"a"},"version":1}"#.to_vec()
}

pub(crate) fn webhook_body(value: &Value) -> Vec<u8> {
    serde_json::to_vec(value).unwrap()
}

pub(crate) fn deauthorized_body() -> Vec<u8> {
    webhook_body(&json!({
        "version": 1,
        "application_id": "200",
        "type": 1,
        "event": {
            "type": "APPLICATION_DEAUTHORIZED",
            "timestamp": "2024-10-18T14:42:53.064834",
            "data": {"user": {"id": "500", "username": "a", "discriminator": "0", "global_name": null, "avatar": null}}
        }
    }))
}

fn signed(body: &[u8]) -> (String, &'static str) {
    (sign(TIMESTAMP, body), TIMESTAMP)
}

#[test]
fn accepts_a_correct_signature() {
    let body = command_body();
    let (signature, timestamp) = signed(&body);
    assert_eq!(
        verifier().verify(SignatureHeaders::new(&signature, timestamp), &body),
        Ok(())
    );
    // Uppercase hex and surrounding whitespace are accepted too
    let upper = format!(" {} ", signature.to_uppercase());
    assert_eq!(
        verifier().verify(SignatureHeaders::new(&upper, timestamp), &body),
        Ok(())
    );
}

#[test]
fn rejects_a_changed_body() {
    let body = command_body();
    let (signature, timestamp) = signed(&body);
    let mut changed = body.clone();
    changed.push(b' ');
    assert_eq!(
        verifier().verify(SignatureHeaders::new(&signature, timestamp), &changed),
        Err(VerifyError::BadSignature)
    );
}

#[test]
fn rejects_a_changed_timestamp() {
    let body = command_body();
    let (signature, _) = signed(&body);
    assert_eq!(
        verifier().verify(SignatureHeaders::new(&signature, "1735689601"), &body),
        Err(VerifyError::BadSignature)
    );
    assert_eq!(
        verifier().verify(SignatureHeaders::new(&signature, ""), &body),
        Err(VerifyError::BadSignature)
    );
}

#[test]
fn rejects_another_apps_key() {
    let body = command_body();
    let (signature, timestamp) = signed(&body);
    let other = SigningKey::from_bytes(&[8; 32]);
    let verifier = Verifier::from_bytes(other.verifying_key().as_bytes()).unwrap();
    assert_eq!(
        verifier.verify(SignatureHeaders::new(&signature, timestamp), &body),
        Err(VerifyError::BadSignature)
    );
}

#[test]
fn rejects_missing_or_malformed_headers() {
    let body = command_body();
    let (signature, timestamp) = signed(&body);
    let v = verifier();
    let missing_signature = SignatureHeaders {
        signature: None,
        timestamp: Some(timestamp),
    };
    assert_eq!(
        v.verify(missing_signature, &body),
        Err(VerifyError::MissingSignature)
    );
    let missing_timestamp = SignatureHeaders {
        signature: Some(&signature),
        timestamp: None,
    };
    assert_eq!(
        v.verify(missing_timestamp, &body),
        Err(VerifyError::MissingTimestamp)
    );
    for bad in ["", "zz", &signature[..126], &format!("{signature}00")] {
        assert_eq!(
            v.verify(SignatureHeaders::new(bad, timestamp), &body),
            Err(VerifyError::MalformedSignature),
            "{bad:?}"
        );
    }
}

#[test]
fn validates_the_public_key_once() {
    assert_eq!(Verifier::new("abc").unwrap_err(), KeyError::Malformed);
    assert_eq!(
        Verifier::new(&"g".repeat(64)).unwrap_err(),
        KeyError::Malformed
    );
    // A value that is not a point on the curve (y = 2 has no x)
    let mut not_a_point = [0u8; 32];
    not_a_point[0] = 2;
    assert_eq!(
        Verifier::from_bytes(&not_a_point).unwrap_err(),
        KeyError::Invalid
    );
    // Surrounding whitespace is ignored (e.g. when read from an environment variable)
    let key = format!("  {}\n", public_key_hex());
    assert_eq!(Verifier::new(&key).unwrap(), verifier());
    // Debug shows the public key
    assert!(format!("{:?}", verifier()).contains(&public_key_hex()));
}

#[test]
fn answers_ping_with_pong() {
    let body = ping_body();
    let (signature, timestamp) = signed(&body);
    let request = verifier()
        .interaction(SignatureHeaders::new(&signature, timestamp), &body)
        .unwrap();
    assert_eq!(request, InteractionRequest::Ping);
    let response = InteractionRequest::ping_response();
    assert_eq!(response.status, 200);
    assert_eq!(response.content_type, Some("application/json"));
    assert_eq!(
        serde_json::from_slice::<Value>(&response.body).unwrap(),
        json!({"type": 1})
    );
}

#[test]
fn requires_a_signature_for_ping_too() {
    let body = ping_body();
    let err = verifier()
        .interaction(SignatureHeaders::default(), &body)
        .unwrap_err();
    assert!(matches!(
        err,
        Rejection::Unauthorized(VerifyError::MissingSignature)
    ));
    assert_eq!(err.response().status, 401);
}

/// The display describes only its own layer and does not repeat the cause (`source`).
#[test]
fn does_not_repeat_the_cause_in_the_rejection_message() {
    let err = Rejection::from(VerifyError::BadSignature);
    let cause = VerifyError::BadSignature.to_string();
    assert!(!err.to_string().contains(&cause), "{err}");
    let source = std::error::Error::source(&err).unwrap();
    assert_eq!(source.to_string(), cause);
}

#[test]
fn reads_interactions() {
    let body = command_body();
    let (signature, timestamp) = signed(&body);
    let InteractionRequest::Interaction(interaction) = verifier()
        .interaction(SignatureHeaders::new(&signature, timestamp), &body)
        .unwrap()
    else {
        panic!("not an interaction");
    };
    assert_eq!(interaction.kind, InteractionType::ApplicationCommand);
    let Some(InteractionData::Command(data)) = &interaction.data else {
        panic!("no command data");
    };
    assert_eq!(data.name, "ping");
}

#[test]
fn rejects_signed_but_unreadable_bodies_as_bad_requests() {
    for body in [&b"not json"[..], br#"{"type": 2}"#] {
        let (signature, timestamp) = signed(body);
        let err = verifier()
            .interaction(SignatureHeaders::new(&signature, timestamp), body)
            .unwrap_err();
        assert!(matches!(err, Rejection::BadRequest(_)), "{err:?}");
        assert_eq!(err.response().status, 400);
    }
}

#[test]
fn writes_interaction_responses_as_json() {
    let response =
        Response::interaction(&InteractionResponse::DeferredChannelMessageWithSource(None));
    assert_eq!(response.status, 200);
    assert_eq!(
        serde_json::from_slice::<Value>(&response.body).unwrap(),
        json!({"type": 5})
    );
}

#[test]
fn answers_webhook_ping_with_204() {
    let body = webhook_body(&json!({"version": 1, "application_id": "200", "type": 0}));
    let (signature, timestamp) = signed(&body);
    let request = verifier()
        .webhook_event(SignatureHeaders::new(&signature, timestamp), &body)
        .unwrap();
    assert_eq!(request, WebhookRequest::Ping);
    let response = Response::no_content();
    assert_eq!((response.status, response.body.len()), (204, 0));
}

#[test]
fn reads_webhook_events() {
    let body = deauthorized_body();
    let (signature, timestamp) = signed(&body);
    let WebhookRequest::Event(event) = verifier()
        .webhook_event(SignatureHeaders::new(&signature, timestamp), &body)
        .unwrap()
    else {
        panic!("not an event");
    };
    assert_eq!(event.application_id.get(), 200);
    assert_eq!(event.event.kind, WebhookEventType::ApplicationDeauthorized);
    let WebhookEvent::ApplicationDeauthorized(data) = event.decode().unwrap() else {
        panic!("not APPLICATION_DEAUTHORIZED");
    };
    assert_eq!(data.user.id.get(), 500);
}

#[test]
fn keeps_the_raw_data_of_unknown_webhook_events() {
    let body = webhook_body(&json!({
        "version": 1, "application_id": "200", "type": 1,
        "event": {"type": "SOMETHING_NEW", "timestamp": "2024-10-18T14:42:53.064834", "data": {"x": 1}}
    }));
    let (signature, timestamp) = signed(&body);
    let WebhookRequest::Event(event) = verifier()
        .webhook_event(SignatureHeaders::new(&signature, timestamp), &body)
        .unwrap()
    else {
        panic!("not an event");
    };
    let decoded = event.decode().unwrap();
    assert!(!decoded.is_known());
    assert!(matches!(decoded, WebhookEvent::Unknown { data, .. } if data == json!({"x": 1})));
}

#[test]
fn accepts_unknown_webhook_payload_types() {
    let body = webhook_body(&json!({"version": 1, "application_id": "200", "type": 9}));
    let (signature, timestamp) = signed(&body);
    let request = verifier()
        .webhook_event(SignatureHeaders::new(&signature, timestamp), &body)
        .unwrap();
    assert!(matches!(request, WebhookRequest::Other(_)), "{request:?}");
}

#[test]
fn requires_a_signature_for_webhook_events() {
    let body = deauthorized_body();
    let (_, timestamp) = signed(&body);
    let wrong = sign(timestamp, b"something else");
    let err = verifier()
        .webhook_event(SignatureHeaders::new(&wrong, timestamp), &body)
        .unwrap_err();
    assert_eq!(err.response().status, 401);
}
