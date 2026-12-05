use hmac::{Hmac, Mac};
use sha2::Sha256;

const TIMESTAMP_PART: &str = "t=";
const SIGNATURE_PART: &str = "v1=";
const MESSAGE_TOLERANCE_SECONDS: i64 = 5 * 60;

fn signer(secret: &str, sent_at: i64, payload: &[u8]) -> Hmac<Sha256> {
    let mut signer =
        Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("any key length works");
    signer.update(format!("{sent_at}.").as_bytes());
    signer.update(payload);
    signer
}

pub fn stripe_signature_for(payload: &[u8], secret: &str, sent_at: i64) -> String {
    let signature = signer(secret, sent_at, payload).finalize().into_bytes();
    format!(
        "{TIMESTAMP_PART}{sent_at},{SIGNATURE_PART}{}",
        hex::encode(signature)
    )
}

pub fn stripe_signature_is_valid(header: &str, payload: &[u8], secret: &str, now: i64) -> bool {
    let parts: Vec<&str> = header.split(',').map(str::trim).collect();
    let Some(sent_at) = parts
        .iter()
        .find_map(|part| part.strip_prefix(TIMESTAMP_PART))
        .and_then(|text| text.parse::<i64>().ok())
    else {
        return false;
    };
    if (now - sent_at).abs() > MESSAGE_TOLERANCE_SECONDS {
        return false;
    }
    parts
        .iter()
        .filter_map(|part| part.strip_prefix(SIGNATURE_PART))
        .filter_map(|text| hex::decode(text).ok())
        .any(|signature| {
            signer(secret, sent_at, payload)
                .verify_slice(&signature)
                .is_ok()
        })
}
