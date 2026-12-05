use std::net::{IpAddr, SocketAddr};

use axum::body::Body;
use axum::extract::{ConnectInfo, State};
use axum::http::header::HOST;
use axum::http::{HeaderMap, HeaderValue, Request};
use axum::middleware::Next;
use axum::response::Response;

use super::errors::ApiError;
use super::public_address::FORWARDED_SCHEME;
use crate::launch::cloudfront_hand_off::CloudfrontHandOff;
use crate::platform::errors::HouseholdError;

pub const HAND_OFF_HEADER: &str = "x-coordinate-cloudfront";
pub const WEB_ADDRESS_HEADER: &str = "x-coordinate-host";
pub const VISITOR_HEADER: &str = "x-coordinate-visitor";
const VISITOR_HEADERS_ANYONE_CAN_WRITE: [&str; 3] =
    ["x-real-ip", "x-forwarded-for", "cf-connecting-ip"];
const CLOUD_VISITOR_HEADER: &str = "x-real-ip";
const ALWAYS_SECURE: HeaderValue = HeaderValue::from_static("https");
const NO_PORT: u16 = 0;
const ONLY_THROUGH_THE_WEB_ADDRESS: &str = "Open Coordinate at its own web address";

struct CloudfrontVisit {
    web_address: HeaderValue,
    visitor: IpAddr,
}

fn header_text<'headers>(headers: &'headers HeaderMap, name: &str) -> Option<&'headers str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

fn visit_handed_over_by_cloudfront(
    headers: &HeaderMap,
    hand_off: &CloudfrontHandOff,
) -> Option<CloudfrontVisit> {
    let offered = header_text(headers, HAND_OFF_HEADER)?;
    if !hand_off.matches(offered) {
        return None;
    }
    Some(CloudfrontVisit {
        web_address: headers.get(WEB_ADDRESS_HEADER)?.clone(),
        visitor: header_text(headers, VISITOR_HEADER)?.trim().parse().ok()?,
    })
}

fn as_the_visitor_sent_it(request: &mut Request<Body>, visit: CloudfrontVisit) {
    let headers = request.headers_mut();
    for name in VISITOR_HEADERS_ANYONE_CAN_WRITE.into_iter().chain([
        HAND_OFF_HEADER,
        WEB_ADDRESS_HEADER,
        VISITOR_HEADER,
    ]) {
        headers.remove(name);
    }
    headers.insert(HOST, visit.web_address);
    headers.insert(FORWARDED_SCHEME, ALWAYS_SECURE);
    if let Ok(visitor) = HeaderValue::from_str(&visit.visitor.to_string()) {
        headers.insert(CLOUD_VISITOR_HEADER, visitor);
    }
    request
        .extensions_mut()
        .insert(ConnectInfo(SocketAddr::new(visit.visitor, NO_PORT)));
}

pub async fn only_visits_through_cloudfront(
    State(hand_off): State<CloudfrontHandOff>,
    mut request: Request<Body>,
    next: Next,
) -> Result<Response, ApiError> {
    let visit = visit_handed_over_by_cloudfront(request.headers(), &hand_off)
        .ok_or_else(|| HouseholdError::Forbidden(ONLY_THROUGH_THE_WEB_ADDRESS.into()))?;
    as_the_visitor_sent_it(&mut request, visit);
    Ok(next.run(request).await)
}
