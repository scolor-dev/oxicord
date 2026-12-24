//! Endpoints not in the `OpenAPI` spec, built from the official docs (listing SKUs, Social SDK
//! application identities, the bot's own nickname). Checked by sending to a fake HTTP server.

use oxicord_model::{
    self as model, ApplicationId, DynamicField, EditCurrentUserNick, GuildId, Nullable,
    PrimaryProfileData, ProfileData, SkuType, UserId,
};

use super::*;
use crate::endpoints::{
    DeleteApplicationIdentity, GetApplicationIdentitiesByExternalId,
    GetApplicationIdentitiesByUserId, GetApplicationIdentityProfile, ListSkus,
    UpdateApplicationIdentityProfile,
};

const APP: ApplicationId = ApplicationId::new(788_708_323_867_885_999);
const USER: UserId = UserId::new(80_351_110_224_678_912);

/// Example Application Identity Profile Object (partial).
const PROFILE: &str = r#"{
  "username": "johndoe123",
  "metadata": null,
  "data": {
    "primary": {"season": "Season 3", "playtime_hours": 69.41, "total_wins": 57},
    "dynamic": [{"type": 2, "name": "my_number", "value": 123.45}]
  }
}"#;

/// The shape of the Response example of Get Application Identities.
const IDENTITIES: &str = r#"{
  "identities": [
    {"user_id": "80351110224678912", "provider_type": "STEAM", "provider_id": "p", "provider_issued_user_id": "ext 1"},
    {"user_id": "80351110224678912", "provider_type": "NONE", "provider_issued_user_id": "ext2"}
  ]
}"#;

fn bot_head(head: &str, start: &str) {
    assert!(head.starts_with(start), "{head}");
    assert!(
        head.contains(&format!("authorization: bot {BOT_TOKEN}")),
        "{head}"
    );
}

#[tokio::test]
async fn lists_skus() {
    // The List SKUs example in sku.mdx
    let body = r#"[
      {"id": "1088510053843210999", "type": 6, "dependent_sku_id": null, "application_id": "788708323867885999",
       "manifest_labels": null, "access_type": 1, "name": "Test Premium", "features": [], "release_date": null,
       "premium": false, "slug": "test-premium", "flags": 128, "show_age_gate": false},
      {"id": "1088510058284990888", "type": 5, "dependent_sku_id": null, "application_id": "788708323867885999",
       "manifest_labels": null, "access_type": 1, "name": "Test Premium", "features": [], "release_date": null,
       "premium": false, "slug": "test-premium", "flags": 128, "show_age_gate": false}
    ]"#;
    let server = Server::start(vec![reply("200 OK", body)]).await;
    let skus = send(&rest(&server.base), &ListSkus::new(APP))
        .await
        .unwrap();
    assert_eq!(skus.len(), 2);
    assert_eq!(skus[1].kind, SkuType::Subscription);
    bot_head(
        &server.requests().await[0],
        "get /applications/788708323867885999/skus http/1.1",
    );
}

#[tokio::test]
async fn updates_and_reads_identity_profiles() {
    let server = Server::start(vec![
        // 201 with the profile on the first write, 204 from the second on
        reply("201 Created", PROFILE),
        reply("204 No Content", ""),
        reply("200 OK", PROFILE),
    ])
    .await;
    let rest = rest(&server.base);
    let body = model::EditApplicationIdentityProfile {
        username: Some("johndoe123".into()),
        data: Some(ProfileData {
            primary: Some(PrimaryProfileData {
                season: Some("Season 3".into()),
                total_wins: Some(57),
                ..Default::default()
            }),
            dynamic: Some(vec![DynamicField::number("my_number", 123.45)]),
        }),
    };
    // External IDs are encoded so they can go in the URL
    let update = UpdateApplicationIdentityProfile::new(APP, USER, "ext/1 ü", body);
    let created = send(&rest, &update).await.unwrap().unwrap();
    assert_eq!(created.username.as_deref(), Some("johndoe123"));
    assert_eq!(send(&rest, &update).await.unwrap(), None);
    let read = send(&rest, &GetApplicationIdentityProfile::new(APP, USER, "ext"))
        .await
        .unwrap();
    assert_eq!(read, created);

    let requests = server.requests_with_bodies().await;
    let path = "/applications/788708323867885999/users/80351110224678912/identities";
    bot_head(
        &requests[0].0,
        &format!("patch {path}/ext%2f1%20%c3%bc/profile http/1.1"),
    );
    assert!(requests[0].0.contains("content-type: application/json"));
    let sent: Value = serde_json::from_slice(&requests[0].1).unwrap();
    assert_eq!(
        sent,
        json!({
            "username": "johndoe123",
            "data": {
                "primary": {"season": "Season 3", "total_wins": 57},
                "dynamic": [{"type": 2, "name": "my_number", "value": 123.45}]
            }
        })
    );
    bot_head(&requests[2].0, &format!("get {path}/ext/profile http/1.1"));
}

#[tokio::test]
async fn finds_and_deletes_identities() {
    let server = Server::start(vec![
        reply("200 OK", IDENTITIES),
        reply("200 OK", r#"{"identities": []}"#),
        reply("204 No Content", ""),
        reply("204 No Content", ""),
    ])
    .await;
    let rest = rest(&server.base);

    let found = send(&rest, &GetApplicationIdentitiesByUserId::new(USER, APP))
        .await
        .unwrap();
    assert_eq!(found.identities.len(), 2);
    assert_eq!(found.identities[0].provider_id.as_deref(), Some("p"));
    assert_eq!(found.identities[1].provider_id, None);
    let none = send(
        &rest,
        &GetApplicationIdentitiesByExternalId::new(APP, "STEAM", "ext 1").provider_id("p q"),
    )
    .await
    .unwrap();
    assert!(none.identities.is_empty());
    let delete = DeleteApplicationIdentity::new(USER, APP, "STEAM", "ext 1");
    send(&rest, &delete).await.unwrap();
    send(&rest, &delete.provider_id("p")).await.unwrap();

    let requests = server.requests_with_bodies().await;
    bot_head(
        &requests[0].0,
        "get /users/80351110224678912/application-identities/788708323867885999 http/1.1",
    );
    bot_head(
        &requests[1].0,
        "get /applications/788708323867885999/application-identities/steam/ext%201?provider_id=p%20q http/1.1",
    );
    let delete_path = "post /users/80351110224678912/application-identities/788708323867885999/steam/ext%201/delete http/1.1";
    bot_head(&requests[2].0, delete_path);
    // The body is optional. Not sent if there are no fields
    assert!(requests[2].1.is_empty());
    assert!(!requests[2].0.contains("content-type"), "{}", requests[2].0);
    bot_head(&requests[3].0, delete_path);
    assert_eq!(requests[3].1, br#"{"provider_id":"p"}"#);
}

#[tokio::test]
#[expect(deprecated, reason = "tests the deprecated endpoint")]
async fn sets_the_nick_with_the_deprecated_endpoint() {
    use crate::endpoints::UpdateMyGuildMemberNick;

    let server = Server::start(vec![reply("200 OK", r#"{"nick": "oxicord"}"#)]).await;
    let request = UpdateMyGuildMemberNick::new(
        GuildId::new(5),
        EditCurrentUserNick {
            nick: Nullable::Value("oxicord".into()),
        },
    )
    .reason("rename");
    let nick = send(&rest(&server.base), &request).await.unwrap();
    assert_eq!(nick.nick, Nullable::Value("oxicord".into()));

    let (head, body) = server.requests_with_bodies().await.remove(0);
    bot_head(&head, "patch /guilds/5/members/@me/nick http/1.1");
    assert!(head.contains("x-audit-log-reason: rename\r\n"), "{head}");
    assert_eq!(body, br#"{"nick":"oxicord"}"#);
}
