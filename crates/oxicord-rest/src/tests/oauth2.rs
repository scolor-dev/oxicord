//! Area: the `OAuth2` token URL within application (`application/x-www-form-urlencoded` bodies
//! and Basic authentication). Checked by sending to a fake HTTP server.

use oxicord_model::{ApplicationId, OAuth2Scope, RefreshToken};

use super::*;
use crate::endpoints::{CreateOauth2Token, GetMyUser, RevokeOauth2Token, TokenTypeHint};
use crate::oauth2::{OAuth2Client, Pkce};

/// The ID and secret from the official docs' examples.
const CLIENT_ID: ApplicationId = ApplicationId::new(332_269_999_912_132_097);
const CLIENT_SECRET: &str = "937it3ow87i4ery69876wqire";
/// The Base64 of `332269999912132097:937it3ow87i4ery69876wqire` (lowercased).
const BASIC: &str =
    "authorization: basic mzmymjy5otk5oteymtmymdk3ojkzn2l0m293oddpngvyety5odc2d3fpcmu=\r\n";
const CODE: &str = "secret-authorization-code";
const REFRESH: &str = "secret-refresh-token";

/// The Access Token Response example.
const TOKEN_RESPONSE: &str = r#"{
  "access_token": "6qrZcUqja7812RVdnEKjpzOL4CvHBFG",
  "token_type": "Bearer",
  "expires_in": 604800,
  "refresh_token": "D43f5y0ahjqew82jZ4NViEr2YafMKhue",
  "scope": "identify"
}"#;

fn client() -> OAuth2Client {
    OAuth2Client::new(CLIENT_ID, CLIENT_SECRET)
}

/// A client without a bot token.
fn oauth_rest(base: &str) -> Rest {
    Rest::without_token_with_base(base)
        .unwrap()
        .with_backoff(BACKOFF)
}

fn form_head(head: &str, path: &str) {
    assert!(
        head.starts_with(&format!("post {path} http/1.1\r\n")),
        "{head}"
    );
    assert!(
        head.contains("content-type: application/x-www-form-urlencoded\r\n"),
        "{head}"
    );
    assert!(!head.contains("authorization: bot"), "{head}");
}

#[tokio::test]
async fn exchanges_a_code_with_basic_auth() {
    let server = Server::start(vec![reply("200 OK", TOKEN_RESPONSE)]).await;
    let request = CreateOauth2Token::authorization_code(client(), CODE, "https://nicememe.website");
    // Even a client with a bot token does not send it
    let token = send(&rest(&server.base), &request).await.unwrap();
    assert_eq!(
        token.access_token.expose(),
        "6qrZcUqja7812RVdnEKjpzOL4CvHBFG"
    );
    assert_eq!(
        token.refresh_token.as_ref().map(RefreshToken::expose),
        Some("D43f5y0ahjqew82jZ4NViEr2YafMKhue")
    );
    assert_eq!(token.expires_in, 604_800);

    let (head, body) = server.requests_with_bodies().await.remove(0);
    form_head(&head, "/oauth2/token");
    assert!(head.contains(BASIC), "{head}");
    assert!(!head.contains(BOT_TOKEN), "{head}");
    assert_eq!(
        String::from_utf8(body).unwrap(),
        format!(
            "grant_type=authorization_code&code={CODE}&redirect_uri=https%3A%2F%2Fnicememe.website"
        )
    );
}

#[tokio::test]
async fn refreshes_with_the_secret_in_the_body() {
    let server = Server::start(vec![reply("200 OK", TOKEN_RESPONSE)]).await;
    let client = OAuth2Client::with_secret_in_body(CLIENT_ID, CLIENT_SECRET);
    send(
        &oauth_rest(&server.base),
        &CreateOauth2Token::refresh_token(client, REFRESH),
    )
    .await
    .unwrap();

    let (head, body) = server.requests_with_bodies().await.remove(0);
    form_head(&head, "/oauth2/token");
    assert!(!head.contains("authorization"), "{head}");
    assert_eq!(
        String::from_utf8(body).unwrap(),
        format!(
            "grant_type=refresh_token&refresh_token={REFRESH}\
             &client_id=332269999912132097&client_secret={CLIENT_SECRET}"
        )
    );
}

#[tokio::test]
async fn gets_a_client_credentials_token() {
    // The Client Credentials Access Token Response example
    let response = r#"{
      "access_token": "6qrZcUqja7812RVdnEKjpzOL4CvHBFG",
      "token_type": "Bearer",
      "expires_in": 604800,
      "scope": "identify connections"
    }"#;
    let server = Server::start(vec![reply("200 OK", response)]).await;
    let request = CreateOauth2Token::client_credentials(
        client(),
        [OAuth2Scope::Identify, OAuth2Scope::Connections],
    );
    let token = send(&oauth_rest(&server.base), &request).await.unwrap();
    assert_eq!(token.refresh_token, None);
    assert_eq!(token.scope, "identify connections");

    let (head, body) = server.requests_with_bodies().await.remove(0);
    form_head(&head, "/oauth2/token");
    assert!(head.contains(BASIC), "{head}");
    assert_eq!(
        String::from_utf8(body).unwrap(),
        "grant_type=client_credentials&scope=identify%20connections"
    );
}

#[tokio::test]
async fn exchanges_a_code_with_pkce_as_a_public_client() {
    let server = Server::start(vec![reply("200 OK", TOKEN_RESPONSE)]).await;
    let pkce = Pkce::from_verifier("abcdefghijklmnopqrstuvwxyz-._~ABCDEFGHIJKLMNOPQ").unwrap();
    let request = CreateOauth2Token::authorization_code(
        OAuth2Client::public(CLIENT_ID),
        CODE,
        "http://localhost/cb",
    )
    .code_verifier(&pkce);
    send(&oauth_rest(&server.base), &request).await.unwrap();

    let (head, body) = server.requests_with_bodies().await.remove(0);
    form_head(&head, "/oauth2/token");
    assert!(!head.contains("authorization"), "{head}");
    assert_eq!(
        String::from_utf8(body).unwrap(),
        format!(
            "grant_type=authorization_code&code={CODE}&redirect_uri=http%3A%2F%2Flocalhost%2Fcb\
             &code_verifier=abcdefghijklmnopqrstuvwxyz-._~ABCDEFGHIJKLMNOPQ&client_id=332269999912132097"
        )
    );
}

#[tokio::test]
async fn revokes_tokens() {
    // The body is read and discarded whether empty or JSON
    let server = Server::start(vec![reply("200 OK", "{}"), reply("200 OK", "")]).await;
    let rest = oauth_rest(&server.base);
    send(&rest, &RevokeOauth2Token::refresh_token(client(), REFRESH))
        .await
        .unwrap();
    let mut access = RevokeOauth2Token::access_token(client(), REFRESH);
    assert_eq!(access.token_type_hint, Some(TokenTypeHint::AccessToken));
    access.token_type_hint = None;
    send(&rest, &access).await.unwrap();

    let requests = server.requests_with_bodies().await;
    form_head(&requests[0].0, "/oauth2/token/revoke");
    assert!(requests[0].0.contains(BASIC), "{}", requests[0].0);
    assert_eq!(
        String::from_utf8(requests[0].1.clone()).unwrap(),
        format!("token={REFRESH}&token_type_hint=refresh_token")
    );
    assert_eq!(
        String::from_utf8(requests[1].1.clone()).unwrap(),
        format!("token={REFRESH}")
    );
}

#[tokio::test]
async fn waits_for_rate_limits_on_the_token_url() {
    let server = Server::start(vec![
        reply(
            "429 Too Many Requests",
            r#"{"retry_after":0.05,"global":false}"#,
        )
        .header("x-ratelimit-scope", "user"),
        reply("200 OK", TOKEN_RESPONSE),
    ])
    .await;
    let request = CreateOauth2Token::refresh_token(client(), REFRESH);
    send(&oauth_rest(&server.base), &request).await.unwrap();
    assert_eq!(server.requests().await.len(), 2);
}

#[tokio::test]
async fn needs_a_bot_token_only_for_bot_endpoints() {
    let server = Server::start(Vec::new()).await;
    let err = send(&oauth_rest(&server.base), &GetMyUser)
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            Error::MissingToken {
                route: "/users/@me"
            }
        ),
        "{err:?}"
    );
    assert!(server.requests().await.is_empty());
    let rest = oauth_rest("http://127.0.0.1:1");
    assert!(format!("{rest:?}").contains("token: None"), "{rest:?}");
}

#[tokio::test]
async fn refuses_client_credentials_without_a_secret() {
    let server = Server::start(Vec::new()).await;
    let request = CreateOauth2Token::client_credentials(OAuth2Client::public(CLIENT_ID), []);
    let err = send(&oauth_rest(&server.base), &request).await.unwrap_err();
    assert!(
        matches!(
            err,
            Error::Encode {
                route: "/oauth2/token",
                ..
            }
        ),
        "{err:?}"
    );
    assert!(server.requests().await.is_empty());
}

#[tokio::test]
async fn reports_oauth2_errors_without_secrets() {
    let server = Server::start(vec![
        reply(
            "400 Bad Request",
            r#"{"error": "invalid_grant", "error_description": "Invalid \"code\" in request."}"#,
        ),
        reply("401 Unauthorized", r#"{"error": "invalid_client"}"#),
    ])
    .await;
    let rest = oauth_rest(&server.base);
    let exchange = CreateOauth2Token::authorization_code(client(), CODE, "https://a.example")
        .code_verifier(&Pkce::from_verifier("v".repeat(43)).unwrap());
    let invalid_grant = send(&rest, &exchange).await.unwrap_err();
    let revoke = RevokeOauth2Token::refresh_token(client(), REFRESH);
    let invalid_client = send(&rest, &revoke).await.unwrap_err();
    server.requests().await;
    // A transport error (the server has closed)
    let http = send(&rest, &exchange).await.unwrap_err();

    assert_eq!(invalid_grant.status(), Some(StatusCode::BAD_REQUEST));
    assert_eq!(
        invalid_grant.to_string(),
        "/oauth2/token: Discord returned 400 Bad Request: invalid_grant: Invalid \"code\" in request."
    );
    assert!(invalid_client.is_unauthorized());
    assert!(invalid_client.to_string().ends_with(": invalid_client"));
    assert!(matches!(http, Error::Http { .. }), "{http:?}");

    for shown in [
        format!("{invalid_grant} {invalid_grant:?}"),
        format!("{invalid_client} {invalid_client:?}"),
        format!("{http} {http:?} {:?}", std::error::Error::source(&http)),
        format!("{exchange:?} {revoke:?} {:?}", exchange.body().unwrap()),
        format!("{:?} {:?}", exchange.auth(), revoke.auth()),
    ] {
        for secret in [CLIENT_SECRET, CODE, REFRESH, &"v".repeat(43)] {
            assert!(!shown.contains(secret), "{secret} leaked: {shown}");
        }
    }
}
