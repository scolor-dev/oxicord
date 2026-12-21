//! 分野 application のエンドポイントを、手元に立てた偽の HTTP サーバーに送って確かめる。

use std::time::Duration;

use discord_model::{
    ApplicationId, EntitlementId, ExternalAuthType, ProvisionalAccountToken, SkuId, UserId,
};
use discord_rest::endpoints::{
    GetApplicationUserRoleConnection, GetEntitlements, PartnerSdkToken, UploadApplicationAttachment,
};
use discord_rest::{File, Rest};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time::timeout;

const WAIT: Duration = Duration::from_secs(5);
const BOT_TOKEN: &str = "secret-bot-token";
const USER_TOKEN: &str = "secret-user-token";

/// 1 件だけ受けて `body` を返す偽サーバー。届いたリクエストの先頭行とヘッダ (小文字) と本文を返す。
async fn serve_once(
    status: &'static str,
    body: &'static str,
) -> (String, tokio::task::JoinHandle<(String, Vec<u8>)>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let task = tokio::spawn(async move {
        let (mut tcp, _) = listener.accept().await.unwrap();
        let mut buf = Vec::new();
        let mut chunk = [0u8; 1024];
        let head_end = loop {
            if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                break i + 4;
            }
            let n = tcp.read(&mut chunk).await.unwrap();
            assert!(n > 0, "connection closed before the request ended");
            buf.extend_from_slice(&chunk[..n]);
        };
        let head = String::from_utf8_lossy(&buf[..head_end]).to_lowercase();
        let length: usize = head
            .lines()
            .find_map(|l| l.strip_prefix("content-length: "))
            .map_or(0, |v| v.trim().parse().unwrap());
        while buf.len() < head_end + length {
            let n = tcp.read(&mut chunk).await.unwrap();
            assert!(n > 0, "connection closed before the body ended");
            buf.extend_from_slice(&chunk[..n]);
        }
        let mut reply = format!("HTTP/1.1 {status}\r\nConnection: close\r\n");
        if !status.starts_with("204") {
            reply += &format!(
                "Content-Type: application/json\r\nContent-Length: {}\r\n",
                body.len()
            );
        }
        reply += "\r\n";
        reply += body;
        tcp.write_all(reply.as_bytes()).await.unwrap();
        tcp.shutdown().await.ok();
        (head, buf[head_end..head_end + length].to_vec())
    });
    (base, task)
}

fn rest(base: &str) -> Rest {
    Rest::with_base(BOT_TOKEN, base).unwrap()
}

#[tokio::test]
async fn sends_the_user_token_for_oauth2_only_endpoints() {
    let (base, task) = serve_once("200 OK", r#"{"platform_name":null,"metadata":{}}"#).await;
    let request = GetApplicationUserRoleConnection::new(ApplicationId::new(1), USER_TOKEN);
    timeout(WAIT, rest(&base).send(&request))
        .await
        .unwrap()
        .unwrap();
    let (head, _) = timeout(WAIT, task).await.unwrap().unwrap();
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
    let (base, task) = serve_once("200 OK", "[]").await;
    let request = GetEntitlements::new(ApplicationId::new(1))
        .user_id(UserId::new(2))
        .sku_ids(vec![SkuId::new(3), SkuId::new(4)])
        .after(EntitlementId::new(5))
        .exclude_ended(true)
        .exclude_deleted(false);
    let entitlements = timeout(WAIT, rest(&base).send(&request))
        .await
        .unwrap()
        .unwrap();
    assert!(entitlements.is_empty());
    let (head, _) = timeout(WAIT, task).await.unwrap().unwrap();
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
    let (base, task) = serve_once(
        "200 OK",
        r#"{"attachment":{"id":"1","filename":"a.png","size":3,"url":"https://example.com/a","proxy_url":"https://example.com/a"}}"#,
    )
    .await;
    let request = UploadApplicationAttachment::new(
        ApplicationId::new(1),
        File::new("a.png", b"PNG".to_vec()).with_content_type("image/png"),
    );
    let uploaded = timeout(WAIT, rest(&base).send(&request))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(uploaded.attachment.filename, "a.png");

    let (head, body) = timeout(WAIT, task).await.unwrap().unwrap();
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
    let (base, task) = serve_once(
        "200 OK",
        r#"{"token_type":"Bearer","access_token":"secret-access","expires_in":3600,"scope":"sdk.social_layer","id_token":"secret-id"}"#,
    )
    .await;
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

    let token = timeout(WAIT, rest(&base).send(&request))
        .await
        .unwrap()
        .unwrap();
    assert!(!format!("{token:?}").contains("secret-access"));
    let (head, body) = timeout(WAIT, task).await.unwrap().unwrap();
    assert!(
        head.starts_with("post /partner-sdk/token http/1.1"),
        "{head}"
    );
    assert!(!head.contains("authorization:"), "{head}");
    let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body["client_secret"], "secret-client");
    assert_eq!(body["external_auth_type"], "OIDC");
}
