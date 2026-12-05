use super::*;

pub const SITE: &str = "coordinate.example";
pub const GROK_RETURN: &str = "https://grok.com/oauth/callback";
pub const VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
pub const CHALLENGE: &str = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";

pub struct ConnectedApp {
    pub client_id: String,
    pub access_token: String,
    pub refresh_token: String,
}

pub fn from_site(visit: Visit) -> Visit {
    visit
        .with_header("host", SITE)
        .with_header("x-forwarded-proto", "https")
}

pub async fn app_registers(app: &Router, name: &str, return_address: &str) -> Reply {
    from_site(Visit::new(app).sent_by_another_site())
        .send(
            "POST",
            "/oauth/register",
            Some(json!({"client_name": name, "redirect_uris": [return_address]})),
        )
        .await
}

pub async fn grok_registers(app: &Router) -> String {
    text_at(
        &app_registers(app, "Grok", GROK_RETURN).await.body,
        &["client_id"],
    )
}

pub fn approval(client_id: &str, household_id: &str) -> Value {
    json!({
        "client_id": client_id,
        "redirect_uri": GROK_RETURN,
        "code_challenge": CHALLENGE,
        "code_challenge_method": "S256",
        "state": "grok-state-1",
        "household_id": household_id,
    })
}

pub async fn allows(person: &Person, client_id: &str, household_id: &str) -> Reply {
    person
        .send(
            "POST",
            "/api/oauth/approve",
            Some(approval(client_id, household_id)),
        )
        .await
}

pub fn code_in(redirect_to: &str) -> String {
    redirect_to
        .split(['?', '&'])
        .find_map(|part| part.strip_prefix("code="))
        .unwrap_or_else(|| panic!("no code in {redirect_to}"))
        .to_string()
}

pub async fn exchanges(app: &Router, client_id: &str, code: &str, verifier: &str) -> Reply {
    let form = format!(
        "grant_type=authorization_code&code={code}&code_verifier={verifier}&client_id={client_id}&redirect_uri={}",
        GROK_RETURN.replace(':', "%3A").replace('/', "%2F")
    );
    from_site(Visit::new(app).sent_by_another_site())
        .send_form("/oauth/token", &form)
        .await
}

pub async fn refreshes(app: &Router, client_id: &str, refresh_token: &str) -> Reply {
    let form =
        format!("grant_type=refresh_token&refresh_token={refresh_token}&client_id={client_id}");
    from_site(Visit::new(app).sent_by_another_site())
        .send_form("/oauth/token", &form)
        .await
}

pub async fn grok_connects(home: &TestHome) -> ConnectedApp {
    let client_id = grok_registers(&home.app).await;
    let allowed = allows(&home.alex, &client_id, &home.household_id).await;
    let code = code_in(&text_at(&allowed.body, &["redirect_to"]));
    let tokens = exchanges(&home.app, &client_id, &code, VERIFIER).await.body;
    ConnectedApp {
        client_id,
        access_token: text_at(&tokens, &["access_token"]),
        refresh_token: text_at(&tokens, &["refresh_token"]),
    }
}
