//! 本物の Discord で `OAuth2` の流れを確かめる。bot のトークンは使わない。
//!
//! 開発者ポータルの `OAuth2` の画面で、Redirects に `REDIRECT_URI` を登録しておく。
//!
//! 1. 認可の URL を出す (ブラウザで開き、認可すると `REDIRECT_URI?code=...` に戻る):
//!
//!        CLIENT_ID=... REDIRECT_URI=http://localhost:8080/callback \
//!            cargo run -p oxicord-rest --example oauth2
//!
//! 2. 戻り先の URL の `code` を交換し、ユーザーとして `GET /users/@me` を呼ぶ:
//!
//!        CLIENT_ID=... CLIENT_SECRET=... REDIRECT_URI=... CODE=... \
//!            cargo run -p oxicord-rest --example oauth2
//!
//!    `REVOKE=1` を足すと、最後にトークンを無効にする。
//!
//! client credentials grant (bot の持ち主のトークン) を試すとき:
//!
//!     MODE=client_credentials CLIENT_ID=... CLIENT_SECRET=... \
//!         cargo run -p oxicord-rest --example oauth2
//!
//! 環境変数:
//! - `CLIENT_ID` (必須): アプリの ID。
//! - `REDIRECT_URI` (認可コードの流れでは必須): 開発者ポータルに登録した戻り先。
//! - `CLIENT_SECRET` (交換と client credentials grant では必須): クライアントの秘密。
//! - `CODE` (任意): 戻り先に付いてきた認可コード。あれば交換し、なければ認可の URL を出す。
//! - `REVOKE` (任意。既定は無効): `1` なら最後にトークンを無効にする。
//! - `MODE` (任意): `client_credentials` なら client credentials grant を試す。
//! - `RUST_LOG` (任意。既定は `info`): ログの細かさ。
//!
//! トークンと秘密は表示しない (スコープと期限だけを出す)。

use oxicord_model::{AccessToken, ApplicationId, OAuth2Scope};
use oxicord_rest::endpoints::{CreateOauth2Token, GetMyUser, RevokeOauth2Token};
use oxicord_rest::oauth2::{AuthorizationUrl, OAuth2Client, Prompt};
use oxicord_rest::{Bearer, Rest};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn env(name: &str) -> Result<String> {
    std::env::var(name).map_err(|_| format!("set {name}").into())
}

fn client_id() -> Result<ApplicationId> {
    let id = env("CLIENT_ID")?;
    let id = id
        .trim()
        .parse()
        .map_err(|_| format!("invalid CLIENT_ID: {id}"))?;
    Ok(ApplicationId::new(id))
}

/// 任意の `0` / `1` の環境変数 (なければ `false`)。それ以外の値なら、その名前を出して止める。
fn flag(name: &str) -> Result<bool> {
    match std::env::var(name).as_deref() {
        Err(_) | Ok("" | "0") => Ok(false),
        Ok("1") => Ok(true),
        Ok(other) => Err(format!("invalid {name}: {other} (use 1 or 0)").into()),
    }
}

fn client() -> Result<OAuth2Client> {
    Ok(OAuth2Client::new(client_id()?, env("CLIENT_SECRET")?))
}

/// `RUST_LOG` を読む。なければ `default`。値がおかしければ、その名前を出して止める。
fn log_filter(default: &str) -> Result<tracing_subscriber::EnvFilter> {
    match std::env::var("RUST_LOG").as_deref() {
        Err(_) | Ok("") => Ok(default.into()),
        Ok(value) => tracing_subscriber::EnvFilter::try_new(value)
            .map_err(|e| format!("invalid RUST_LOG: {e}").into()),
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(log_filter("info")?)
        .init();

    match std::env::var("MODE").as_deref() {
        Ok("client_credentials") => return client_credentials().await,
        Err(_) | Ok("") => {}
        Ok(other) => return Err(format!("invalid MODE: {other} (use client_credentials)").into()),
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
        .state("oxicord-example")
        .prompt(Prompt::Consent);
    println!("open this URL and authorize, then run again with CODE=<code in the redirect>:");
    println!("{url}");
    Ok(())
}

async fn exchange(code: &str) -> Result<()> {
    let revoke = flag("REVOKE")?;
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
            .send(&CreateOauth2Token::refresh_token(
                client.clone(),
                refresh.clone(),
            ))
            .await?;
        print!("refreshed: ");
        show(&refreshed);
        if revoke {
            // その認可のトークンはすべて無効になる
            rest.send(&RevokeOauth2Token::access_token(
                client,
                refreshed.access_token.clone(),
            ))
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
