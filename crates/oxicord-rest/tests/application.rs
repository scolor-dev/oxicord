//! Area: application (role connections, entitlements, attachments, Social SDK). Checked by sending to a fake HTTP server.

mod common;

use oxicord_model::{
    ApplicationId, EntitlementId, ExternalAuthType, ProvisionalAccountToken, SkuId, UserId,
};
use oxicord_rest::File;
use oxicord_rest::endpoints::{
    GetApplicationUserRoleConnection, GetEntitlements, PartnerSdkToken, UploadApplicationAttachment,
};

use common::{BOT_TOKEN, Server, USER_TOKEN, reply, rest, send};

#[tokio::test]
async fn sends_the_user_token_for_oauth2_only_endpoints() {
    let server = Server::start(vec![reply(
        "200 OK",
        r#"{"platform_name":null,"metadata":{}}"#,
    )])
    .await;
    let request = GetApplicationUserRoleConnection::new(ApplicationId::new(1), USER_TOKEN);
    send(&rest(&server.base), &request).await;
    let (head, _) = server.requests_with_bodies().await.remove(0);
    assert!(
        head.starts_with("get /users/@me/applications/1/role-connection http/1.1"),
        "{head}"
    );
    assert!(
        head.contains(&format!("authorization: bearer {USER_TOKEN}\r\n")),
        "{head}"
    );
    assert!(!head.contains(BOT_TOKEN), "{head}");
    assert!(!format!("{request:?}").contains(USER_TOKEN));
}

#[tokio::test]
async fn joins_sku_ids_with_commas() {
    let server = Server::start(vec![reply("200 OK", "[]")]).await;
    let request = GetEntitlements::new(ApplicationId::new(1))
        .user_id(UserId::new(2))
        .sku_ids(vec![SkuId::new(3), SkuId::new(4)])
        .after(EntitlementId::new(5))
        .exclude_ended(true)
        .exclude_deleted(false);
    let entitlements = send(&rest(&server.base), &request).await;
    assert!(entitlements.is_empty());
    let (head, _) = server.requests_with_bodies().await.remove(0);
    assert!(
        head.starts_with(
            "get /applications/1/entitlements?user_id=2&sku_ids=3%2c4&after=5\
             &exclude_ended=true&exclude_deleted=false http/1.1"
        ),
        "{head}"
    );
    assert!(
        head.contains(&format!("authorization: bot {BOT_TOKEN}")),
        "{head}"
    );
}

#[tokio::test]
async fn uploads_an_attachment_as_a_file_part() {
    let server = Server::start(vec![reply("200 OK", r#"{"attachment":{"id":"1","filename":"a.png","size":3,"url":"https://example.com/a","proxy_url":"https://example.com/a"}}"#)]).await;
    let request = UploadApplicationAttachment::new(
        ApplicationId::new(1),
        File::new("a.png", b"PNG".to_vec()).content_type("image/png"),
    );
    let uploaded = send(&rest(&server.base), &request).await;
    assert_eq!(uploaded.attachment.filename, "a.png");

    let (head, body) = server.requests_with_bodies().await.remove(0);
    assert!(
        head.starts_with("post /applications/1/attachment http/1.1"),
        "{head}"
    );
    let boundary = head
        .lines()
        .find_map(|l| l.strip_prefix("content-type: multipart/form-data; boundary="))
        .expect("multipart content type")
        .trim()
        .to_owned();
    let expected = format!(
        "--{boundary}\r\n\
         Content-Disposition: form-data; name=\"file\"; filename=\"a.png\"\r\n\
         Content-Type: image/png\r\n\r\n\
         PNG\r\n\
         --{boundary}--\r\n"
    );
    assert_eq!(String::from_utf8(body).unwrap(), expected);
}

#[tokio::test]
async fn sends_no_bot_token_for_client_credential_endpoints() {
    let server = Server::start(vec![reply("200 OK", r#"{"token_type":"Bearer","access_token":"secret-access","expires_in":3600,"scope":"sdk.social_layer","id_token":"secret-id"}"#)]).await;
    let request = PartnerSdkToken::new(ProvisionalAccountToken {
        client_id: ApplicationId::new(1),
        client_secret: Some("secret-client".into()),
        external_auth_token: "secret-external".into(),
        external_auth_type: ExternalAuthType::Oidc,
    });
    let debug = format!("{request:?}");
    assert!(
        !debug.contains("secret-client") && !debug.contains("secret-external"),
        "{debug}"
    );

    let token = send(&rest(&server.base), &request).await;
    assert!(!format!("{token:?}").contains("secret-access"));
    let (head, body) = server.requests_with_bodies().await.remove(0);
    assert!(
        head.starts_with("post /partner-sdk/token http/1.1"),
        "{head}"
    );
    assert!(!head.contains("authorization:"), "{head}");
    let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body["client_secret"], "secret-client");
    assert_eq!(body["external_auth_type"], "OIDC");
}
