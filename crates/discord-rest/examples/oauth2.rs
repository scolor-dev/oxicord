//! 本物の Discord で `OAuth2` の流れを確かめる。bot のトークンは使わない。
//!
//! 開発者ポータルの `OAuth2` の画面で、Redirects に `REDIRECT_URI` を登録しておく。
//!
//! 1. 認可の URL を出す (ブラウザで開き、認可すると `REDIRECT_URI?code=...` に戻る):
//!
//!        CLIENT_ID=... REDIRECT_URI=http://localhost:8080/callback \
//!            cargo run -p discord-rest --example oauth2
//!
//! 2. 戻り先の URL の `code` を交換し、ユーザーとして `GET /users/@me` を呼ぶ:
//!
//!        CLIENT_ID=... CLIENT_SECRET=... REDIRECT_URI=... CODE=... \
//!            cargo run -p discord-rest --example oauth2
//!
//!    `REVOKE=1` を足すと、最後にトークンを無効にする。
//!
//! client credentials grant (bot の持ち主のトークン) を試すとき:
//!
//!     MODE=client_credentials CLIENT_ID=... CLIENT_SECRET=... \
//!         cargo run -p discord-rest --example oauth2
//!
//! トークンと秘密は表示しない (スコープと期限だけを出す)。

use discord_model::{AccessToken, ApplicationId, OAuth2Scope};
use discord_rest::endpoints::{CreateOauth2Token, GetMyUser, RevokeOauth2Token, TokenTypeHint};
use discord_rest::oauth2::{AuthorizationUrl, OAuth2Client, Prompt};
use discord_rest::{Bearer, Rest};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn env(name: &str) -> Result<String> {
    std::env::var(name).map_err(|_| format!("set {name}").into())
}

fn client_id() -> Result<ApplicationId> {
    Ok(ApplicationId::new(env("CLIENT_ID")?.trim().parse()?))
}

fn client() -> Result<OAuth2Client> {
    Ok(OAuth2Client::new(client_id()?, env("CLIENT_SECRET")?))
}

#[tokio::main]
async fn main() -> Result<()> {
    if std::env::var("MODE").as_deref() == Ok("client_credentials") {
        return client_credentials().await;
    }
    match std::env::var("CODE") {
        Ok(code) => exchange(&code).await,
        Err(_) => {
            print_authorization_url()?;
            Ok(())
        }
    }
}

fn print_authorization_url() -> Result<()> {
    let url = AuthorizationUrl::code(client_id()?, [OAuth2Scope::Identify], env("REDIRECT_URI")?)
        .state("rikka-example")
        .prompt(Prompt::Consent);
    println!("open this URL and authorize, then run again with CODE=<code in the redirect>:");
    println!("{url}");
    Ok(())
}

async fn exchange(code: &str) -> Result<()> {
    let rest = Rest::without_token()?;
    let client = client()?;
    let token = rest
        .send(&CreateOauth2Token::authorization_code(
            client.clone(),
            code,
            env("REDIRECT_URI")?,
        ))
        .await?;
    show(&token);

    let me = rest.send(&Bearer::new(GetMyUser, &token)).await?;
    println!("authorized user: {} ({})", me.username, me.id);

    if let Some(refresh) = &token.refresh_token {
        let refreshed = rest
            .send(&CreateOauth2Token::refresh_token(client.clone(), refresh))
            .await?;
        print!("refreshed: ");
        show(&refreshed);
        if std::env::var("REVOKE").is_ok() {
            // その認可のトークンはすべて無効になる
            rest.send(
                &RevokeOauth2Token::new(client, &refreshed.access_token)
                    .token_type_hint(TokenTypeHint::AccessToken),
            )
            .await?;
            println!("revoked");
        }
    }
    Ok(())
}

async fn client_credentials() -> Result<()> {
    let rest = Rest::without_token()?;
    let token = rest
        .send(&CreateOauth2Token::client_credentials(
            client()?,
            [OAuth2Scope::Identify],
        ))
        .await?;
    show(&token);
    let me = rest.send(&Bearer::new(GetMyUser, &token)).await?;
    println!("token owner: {} ({})", me.username, me.id);
    Ok(())
}

/// トークンそのものは出さない。
fn show(token: &AccessToken) {
    println!(
        "token: type={} scope={:?} expires_in={}s refresh_token={}",
        token.token_type,
        token.scope,
        token.expires_in,
        token.refresh_token.is_some()
    );
}
