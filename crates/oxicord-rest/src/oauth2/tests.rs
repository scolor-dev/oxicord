//! Tests for [`super`] (the authorization URL, PKCE, and reading redirects).

use oxicord_model::{ApplicationId, ApplicationIntegrationType, GuildId, OAuth2Scope, Permissions};

use super::*;

const CLIENT_ID: ApplicationId = ApplicationId::new(157_730_590_492_196_864);

#[test]
fn builds_the_documented_authorization_url() {
    // Exactly the same as the Authorization URL Example in the official docs
    let url = AuthorizationUrl::code(
        CLIENT_ID,
        [OAuth2Scope::Identify, OAuth2Scope::GuildsJoin],
        "https://nicememe.website",
    )
    .state("15773059ghq9183habn")
    .prompt(Prompt::Consent)
    .integration_type(ApplicationIntegrationType::GuildInstall);
    assert_eq!(
        url.to_string(),
        "https://discord.com/oauth2/authorize?response_type=code&client_id=157730590492196864\
         &scope=identify%20guilds.join&state=15773059ghq9183habn\
         &redirect_uri=https%3A%2F%2Fnicememe.website&prompt=consent&integration_type=0"
    );

    // The Webhooks URL Example
    let url = AuthorizationUrl::code(
        CLIENT_ID,
        [OAuth2Scope::WebhookIncoming],
        "https://nicememe.website",
    )
    .state("15773059ghq9183habn");
    assert_eq!(
        url.to_url(),
        "https://discord.com/oauth2/authorize?response_type=code&client_id=157730590492196864\
         &scope=webhook.incoming&state=15773059ghq9183habn\
         &redirect_uri=https%3A%2F%2Fnicememe.website"
    );
}

#[test]
fn builds_bot_and_implicit_urls() {
    // The Bot Authorization Flow URL Example
    let url = AuthorizationUrl::bot(CLIENT_ID, Permissions::from_bits(1));
    assert_eq!(
        url.to_url(),
        "https://discord.com/oauth2/authorize?client_id=157730590492196864&scope=bot&permissions=1"
    );

    // The rest of the Bot Auth Parameters
    let url = AuthorizationUrl::bot(CLIENT_ID, Permissions::SEND_MESSAGES)
        .scope(OAuth2Scope::ApplicationsCommands)
        .guild_id(GuildId::new(42))
        .disable_guild_select(true)
        .integration_type(ApplicationIntegrationType::GuildInstall);
    assert_eq!(
        url.to_url(),
        "https://discord.com/oauth2/authorize?client_id=157730590492196864\
         &scope=bot%20applications.commands&integration_type=0&permissions=2048\
         &guild_id=42&disable_guild_select=true"
    );

    // The Implicit Grant Authorization URL Example (only the field order differs)
    let url = AuthorizationUrl::implicit(
        ApplicationId::new(290_926_444_748_734_499),
        [OAuth2Scope::Identify],
    )
    .state("15773059ghq9183habn");
    let documented = "https://discord.com/oauth2/authorize?response_type=token\
                      &client_id=290926444748734499&state=15773059ghq9183habn&scope=identify";
    let sorted = |url: &str| {
        let (base, query) = url.split_once('?').unwrap();
        let mut pairs: Vec<&str> = query.split('&').collect();
        pairs.sort_unstable();
        (base.to_owned(), pairs.join("&"))
    };
    assert_eq!(sorted(&url.to_url()), sorted(documented));
}

#[test]
fn encodes_values_that_need_it() {
    let url = AuthorizationUrl::code(
        CLIENT_ID,
        [OAuth2Scope::Identify],
        "http://localhost:8080/cb?a=b&c=d",
    )
    .state("ステート/&=+ #")
    .prompt(Prompt::None);
    let query = url.to_url();
    assert!(
        query.contains("&state=%E3%82%B9%E3%83%86%E3%83%BC%E3%83%88%2F%26%3D%2B%20%23&"),
        "{query}"
    );
    assert!(
        query.contains(
            "&redirect_uri=http%3A%2F%2Flocalhost%3A8080%2Fcb%3Fa%3Db%26c%3Dd&prompt=none"
        ),
        "{query}"
    );
    // Parsing back a URL we built gives the same values
    let back = AuthorizationRedirect::parse(&query);
    assert_eq!(back.state.as_deref(), Some("ステート/&=+ #"));
}

#[test]
fn makes_pkce_challenges() {
    let pkce = Pkce::from_verifier("abcdefghijklmnopqrstuvwxyz-._~ABCDEFGHIJKLMNOPQ").unwrap();
    // Values computed with Python's hashlib and base64
    assert_eq!(
        pkce.challenge(),
        "0kSwJO2gOnL0WlQF9VU-H2TN8pfGdeiKNYz7YJS1GBo"
    );
    let url =
        AuthorizationUrl::code(CLIENT_ID, [OAuth2Scope::Identify], "https://a.example").pkce(&pkce);
    assert!(url.to_url().ends_with(
        "&code_challenge=0kSwJO2gOnL0WlQF9VU-H2TN8pfGdeiKNYz7YJS1GBo&code_challenge_method=S256"
    ));
    assert!(!format!("{pkce:?}").contains("abcdefghij"));

    let generated = Pkce::generate().unwrap();
    assert_eq!(generated.verifier().expose().len(), 43);
    assert_ne!(generated, Pkce::generate().unwrap());
    assert_eq!(
        Pkce::from_verifier(generated.verifier().expose()).unwrap(),
        generated
    );

    for bad in ["short", &"a".repeat(129), &format!("{}!", "a".repeat(43))] {
        assert!(
            matches!(Pkce::from_verifier(bad), Err(PkceError::InvalidVerifier)),
            "{bad}"
        );
    }
}

#[test]
fn keeps_the_random_error_as_the_source() {
    let e = PkceError::Random(getrandom::Error::UNSUPPORTED);
    let source = std::error::Error::source(&e).expect("source");
    assert_eq!(
        source.to_string(),
        getrandom::Error::UNSUPPORTED.to_string()
    );
    // The cause is not repeated in the Display output
    assert_eq!(
        e.to_string(),
        "failed to get random bytes for code_verifier"
    );
}

#[test]
fn reads_the_documented_redirects() {
    // The Authorization Code Grant Redirect URL Example
    let redirect = AuthorizationRedirect::parse(
        "https://nicememe.website/?code=NhhvTDYsFcdgNLnnLijcl7Ku7bEEeee&state=15773059ghq9183habn&iss=https%3A%2F%2Fdiscord.com",
    );
    assert_eq!(
        redirect.code("15773059ghq9183habn").unwrap().expose(),
        "NhhvTDYsFcdgNLnnLijcl7Ku7bEEeee"
    );
    assert_eq!(redirect.iss.as_deref(), Some(ISSUER));
    assert!(!format!("{redirect:?}").contains("NhhvTDYs"));

    // The Implicit Grant Redirect URL Example
    let redirect = AuthorizationRedirect::parse(
        "https://findingfakeurlsisprettyhard.tv/#access_token=RTfP0OK99U3kbRtHOoKLmJbOn45PjL&token_type=Bearer&expires_in=604800&scope=identify&state=15773059ghq9183habn&iss=https%3A%2F%2Fdiscord.com",
    );
    redirect.verify(Some("15773059ghq9183habn")).unwrap();
    let token = redirect.token.as_ref().unwrap();
    assert_eq!(
        token.access_token.expose(),
        "RTfP0OK99U3kbRtHOoKLmJbOn45PjL"
    );
    assert_eq!(token.token_type, "Bearer");
    assert_eq!(token.expires_in, 604_800);
    assert_eq!(token.scope, "identify");
    assert_eq!(redirect.code, None);
    assert!(!format!("{redirect:?}").contains("RTfP0OK9"));

    // When bot is requested together with other scopes (Advanced Bot Authorization)
    let redirect = AuthorizationRedirect::parse("?code=c&state=s&guild_id=42&permissions=2048");
    assert_eq!(redirect.guild_id, Some(GuildId::new(42)));
    assert_eq!(redirect.permissions, Some(Permissions::SEND_MESSAGES));
}

#[test]
fn rejects_bad_redirects() {
    let denied = AuthorizationRedirect::parse(
        "error=access_denied&error_description=The+resource+owner+denied+the+request&state=s",
    );
    assert_eq!(
        denied.code("s").unwrap_err(),
        RedirectError::Denied {
            error: "access_denied".into(),
            description: Some("The resource owner denied the request".into()),
        }
    );
    let redirect = AuthorizationRedirect::parse("code=c&state=other");
    assert_eq!(
        redirect.code("s").unwrap_err(),
        RedirectError::StateMismatch
    );
    let redirect = AuthorizationRedirect::parse("code=c&state=s&iss=https%3A%2F%2Fevil.example");
    assert_eq!(
        redirect.code("s").unwrap_err(),
        RedirectError::IssuerMismatch
    );
    let redirect = AuthorizationRedirect::parse("state=s");
    assert_eq!(redirect.code("s").unwrap_err(), RedirectError::Missing);
    // state came back even though none was sent
    assert_eq!(
        AuthorizationRedirect::parse("code=c&state=s").verify(None),
        Err(RedirectError::StateMismatch)
    );
    // A malformed %
    assert_eq!(
        AuthorizationRedirect::parse("state=%E3%2&code=%zz")
            .state
            .as_deref(),
        Some("\u{fffd}%2")
    );
}

#[test]
fn encodes_base64_and_basic_credentials() {
    for (bytes, standard, url_safe) in [
        (&b""[..], "", ""),
        (b"f", "Zg==", "Zg"),
        (b"fo", "Zm8=", "Zm8"),
        (b"foo", "Zm9v", "Zm9v"),
        (b"foob", "Zm9vYg==", "Zm9vYg"),
        (b"\xfb\xff", "+/8=", "-_8"),
    ] {
        assert_eq!(base64(bytes, STANDARD, true), standard);
        assert_eq!(base64(bytes, URL_SAFE, false), url_safe);
    }
    // The ID and secret from the official docs' example (the same value as Python's requests)
    assert_eq!(
        basic_credentials(
            ApplicationId::new(332_269_999_912_132_097),
            &ClientSecret::new("937it3ow87i4ery69876wqire")
        ),
        "Basic MzMyMjY5OTk5OTEyMTMyMDk3OjkzN2l0M293ODdpNGVyeTY5ODc2d3FpcmU="
    );
}

#[test]
fn hides_secrets() {
    let secret = ClientSecret::new(" client-secret\n");
    let client = OAuth2Client::new(CLIENT_ID, secret.clone());
    let post = OAuth2Client::with_secret_in_body(CLIENT_ID, &secret);
    let shown = format!("{secret:?} {client:?} {post:?}");
    assert!(!shown.contains("client-secret"), "{shown}");
    // The client holds the secret with surrounding whitespace trimmed
    for credential in [client.credential, post.credential] {
        let (ClientCredential::Basic(secret) | ClientCredential::Post(secret)) = credential else {
            panic!("no secret");
        };
        assert_eq!(secret.expose(), "client-secret");
    }
}

#[test]
fn trims_the_verifier() {
    let verifier = "abcdefghijklmnopqrstuvwxyz-._~ABCDEFGHIJKLMNOPQ";
    let pkce = Pkce::from_verifier(format!(" {verifier}\n")).unwrap();
    assert_eq!(pkce.verifier().expose(), verifier);
    assert_eq!(pkce, Pkce::from_verifier(verifier).unwrap());
}

#[test]
fn trims_the_code_in_redirects_and_exchanges() {
    let redirect = AuthorizationRedirect::parse("code=%20abc%0A&state=s");
    assert_eq!(redirect.code("s").unwrap().expose(), "abc");
    let exchange = crate::endpoints::CreateOauth2Token::authorization_code(
        OAuth2Client::public(CLIENT_ID),
        " abc\n",
        "https://a.example",
    );
    let crate::endpoints::TokenGrant::AuthorizationCode { code, .. } = &exchange.grant else {
        panic!("not an authorization code grant");
    };
    assert_eq!(code.expose(), "abc");
}
