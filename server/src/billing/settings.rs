use super::model::BillingSettings;

const SECRET_KEY: (&str, &[&str]) = ("STRIPE_SECRET_KEY", &["sk_", "rk_"]);
const WEBHOOK_SECRET: (&str, &[&str]) = ("STRIPE_WEBHOOK_SECRET", &["whsec_"]);
const MONTHLY_PRICE: (&str, &[&str]) = ("STRIPE_MONTHLY_PRICE", &["price_"]);
const YEARLY_PRICE: (&str, &[&str]) = ("STRIPE_YEARLY_PRICE", &["price_"]);
const SITE_ADDRESS: (&str, &[&str]) = ("COORDINATE_SITE_ADDRESS", &["https://"]);
const EVERY_SETTING: [(&str, &[&str]); 5] = [
    SECRET_KEY,
    WEBHOOK_SECRET,
    MONTHLY_PRICE,
    YEARLY_PRICE,
    SITE_ADDRESS,
];

fn checked(
    (name, starts): (&str, &[&str]),
    lookup: &impl Fn(&str) -> Option<String>,
) -> Result<String, String> {
    let value = lookup(name)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("Billing needs every Stripe setting: {name} is missing"))?;
    if !starts.iter().any(|start| value.starts_with(start)) {
        return Err(format!("{name} should start with {}", starts.join(" or ")));
    }
    Ok(value)
}

impl BillingSettings {
    pub fn from_lookup(
        lookup: impl Fn(&str) -> Option<String>,
    ) -> Result<Option<BillingSettings>, String> {
        let is_any_given = EVERY_SETTING
            .iter()
            .any(|(name, _)| lookup(name).is_some_and(|value| !value.trim().is_empty()));
        if !is_any_given {
            return Ok(None);
        }
        Ok(Some(BillingSettings {
            secret_key: checked(SECRET_KEY, &lookup)?,
            webhook_secret: checked(WEBHOOK_SECRET, &lookup)?,
            monthly_price: checked(MONTHLY_PRICE, &lookup)?,
            yearly_price: checked(YEARLY_PRICE, &lookup)?,
            site_address: checked(SITE_ADDRESS, &lookup)?
                .trim_end_matches('/')
                .to_string(),
        }))
    }

    pub fn from_environment() -> Result<Option<BillingSettings>, String> {
        BillingSettings::from_lookup(|name| std::env::var(name).ok())
    }
}

impl std::fmt::Debug for BillingSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BillingSettings")
            .field("monthly_price", &self.monthly_price)
            .field("yearly_price", &self.yearly_price)
            .field("site_address", &self.site_address)
            .finish_non_exhaustive()
    }
}
