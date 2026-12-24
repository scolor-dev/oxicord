//! Tries the `OAuth2` flow against real Discord. Does not use a bot token.
//!
//! Register `REDIRECT_URI` under Redirects on the `OAuth2` page of the Developer Portal first.
//!
//! 1. Print the authorization URL (open it in a browser; authorizing returns to `REDIRECT_URI?code=...`):
//!
//!        CLIENT_ID=... REDIRECT_URI=http://localhost:8080/callback \
//!            cargo run -p oxicord-rest --example oauth2
//!
//! 2. Exchange the `code` from the redirect URL and call `GET /users/@me` as the user:
//!
//!        CLIENT_ID=... CLIENT_SECRET=... REDIRECT_URI=... CODE=... \
//!            cargo run -p oxicord-rest --example oauth2
//!
//!    Add `REVOKE=1` to revoke the token at the end.
//!
//! To try the client credentials grant (a token for the bot's owner):
//!
//!     MODE=client_credentials CLIENT_ID=... CLIENT_SECRET=... \
//!         cargo run -p oxicord-rest --example oauth2
//!
//! Environment variables:
//! - `CLIENT_ID` (required): the application ID.
//! - `REDIRECT_URI` (required for the authorization code flow): the redirect registered in the Developer Portal.
//! - `CLIENT_SECRET` (required for the exchange and the client credentials grant): the client secret.
//! - `CODE` (optional): the authorization code from the redirect. If set, it is exchanged; otherwise the authorization URL is printed.
//! - `REVOKE` (optional, default off): if `1`, revokes the token at the end.
//! - `MODE` (optional): if `client_credentials`, tries the client credentials grant.
//! - `RUST_LOG` (optional, default `info`): the log verbosity.
//!
//! Tokens and secrets are never printed (only the scopes and expiry are shown).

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

/// An optional `0` / `1` environment variable (`false` if unset). For any other value, stops and names the variable.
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

/// Reads `RUST_LOG`, or `default` if unset. If the value is invalid, stops and names the variable.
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
            // Every token of that authorization is revoked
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

/// Does not print the token itself.
fn show(token: &AccessToken) {
    println!(
        "token: type={} scope={:?} expires_in={}s refresh_token={}",
        token.token_type,
        token.scope,
        token.expires_in,
        token.refresh_token.is_some()
    );
}
