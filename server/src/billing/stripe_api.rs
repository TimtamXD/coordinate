use std::time::Duration;

use serde_json::Value;

use super::model::{CheckoutRequest, PortalRequest, StripeSubscription};
use super::stripe::{StripeFuture, StripeGateway};

const STRIPE_ADDRESS: &str = "https://api.stripe.com/v1";
const STRIPE_WAIT: Duration = Duration::from_secs(10);
const IDEMPOTENCY_HEADER: &str = "Idempotency-Key";

fn pair(name: &str, value: impl ToString) -> (String, String) {
    (name.to_string(), value.to_string())
}

pub fn checkout_form(request: &CheckoutRequest) -> Vec<(String, String)> {
    let mut form = vec![
        pair("mode", "subscription"),
        pair("line_items[0][price]", &request.price_id),
        pair("line_items[0][quantity]", 1),
        pair("client_reference_id", &request.household_id),
        pair("metadata[household_id]", &request.household_id),
        pair(
            "subscription_data[metadata][household_id]",
            &request.household_id,
        ),
        pair("success_url", &request.success_url),
        pair("cancel_url", &request.cancel_url),
    ];
    match (&request.customer_id, &request.customer_email) {
        (Some(customer_id), _) => form.push(pair("customer", customer_id)),
        (None, Some(email)) => form.push(pair("customer_email", email)),
        (None, None) => {}
    }
    if let Some(trial_end) = request.trial_ends_at {
        form.push(pair("subscription_data[trial_end]", trial_end));
    }
    form
}

fn text(answer: &Value, field: &str) -> Option<String> {
    answer[field].as_str().map(str::to_string)
}

pub fn subscription_from(answer: &Value) -> Result<StripeSubscription, String> {
    let first_item = &answer["items"]["data"][0];
    Ok(StripeSubscription {
        id: text(answer, "id").ok_or("Stripe's answer had no subscription")?,
        customer_id: text(answer, "customer").unwrap_or_default(),
        status: text(answer, "status").unwrap_or_default(),
        price_id: first_item["price"]["id"].as_str().map(str::to_string),
        period_ends_at: answer["current_period_end"]
            .as_i64()
            .or_else(|| first_item["current_period_end"].as_i64()),
        cancels_at_period_end: answer["cancel_at_period_end"].as_bool().unwrap_or(false)
            || answer["cancel_at"].is_i64(),
        household_id: answer["metadata"]["household_id"]
            .as_str()
            .map(str::to_string),
    })
}

pub fn subscription_address(subscription_id: &str) -> Result<String, String> {
    let is_plain_id = !subscription_id.is_empty()
        && subscription_id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_');
    if !is_plain_id {
        return Err("that isn't a Stripe subscription id".into());
    }
    Ok(format!("{STRIPE_ADDRESS}/subscriptions/{subscription_id}"))
}

pub struct StripeApi {
    client: reqwest::Client,
    secret_key: String,
}

impl StripeApi {
    pub fn new(secret_key: &str) -> StripeApi {
        StripeApi {
            client: reqwest::Client::builder()
                .timeout(STRIPE_WAIT)
                .build()
                .unwrap_or_default(),
            secret_key: secret_key.to_string(),
        }
    }

    async fn answer_to(&self, request: reqwest::RequestBuilder) -> Result<Value, String> {
        let response = request
            .bearer_auth(&self.secret_key)
            .send()
            .await
            .map_err(|problem| format!("couldn't reach Stripe: {problem}"))?;
        let status = response.status();
        let body = response
            .bytes()
            .await
            .map_err(|problem| format!("unreadable Stripe answer: {problem}"))?;
        let answer: Value = serde_json::from_slice(&body)
            .map_err(|problem| format!("unreadable Stripe answer: {problem}"))?;
        if !status.is_success() {
            return Err(format!(
                "Stripe said {status}: {}",
                answer["error"]["message"]
            ));
        }
        Ok(answer)
    }

    async fn page_address(&self, request: reqwest::RequestBuilder) -> Result<String, String> {
        let answer = self.answer_to(request).await?;
        text(&answer, "url").ok_or_else(|| "Stripe's answer had no page address".to_string())
    }
}

impl StripeGateway for StripeApi {
    fn start_checkout(&self, request: CheckoutRequest) -> StripeFuture<'_, String> {
        Box::pin(async move {
            let call = self
                .client
                .post(format!("{STRIPE_ADDRESS}/checkout/sessions"))
                .header(IDEMPOTENCY_HEADER, &request.idempotency_key)
                .form(&checkout_form(&request));
            self.page_address(call).await
        })
    }

    fn open_portal(&self, request: PortalRequest) -> StripeFuture<'_, String> {
        Box::pin(async move {
            let call = self
                .client
                .post(format!("{STRIPE_ADDRESS}/billing_portal/sessions"))
                .form(&[
                    pair("customer", &request.customer_id),
                    pair("return_url", &request.return_url),
                ]);
            self.page_address(call).await
        })
    }

    fn subscription(&self, subscription_id: &str) -> StripeFuture<'_, StripeSubscription> {
        let address = subscription_address(subscription_id);
        Box::pin(async move {
            let address = address?;
            let answer = self.answer_to(self.client.get(address)).await?;
            subscription_from(&answer)
        })
    }
}
