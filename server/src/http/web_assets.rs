use axum::http::header::CONTENT_TYPE;
use axum::http::{StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use rust_embed::RustEmbed;

const INDEX_PAGE: &str = "index.html";

#[derive(RustEmbed)]
#[folder = "../web/dist/"]
struct WebAssets;

const NOT_DASHBOARD_PREFIXES: [&str; 3] = [".well-known/", "api/", "mcp"];

pub async fn serve_dashboard(uri: Uri) -> Response {
    let wanted = uri.path().trim_start_matches('/');
    if NOT_DASHBOARD_PREFIXES
        .iter()
        .any(|prefix| wanted.starts_with(prefix))
    {
        return StatusCode::NOT_FOUND.into_response();
    }
    asset_response(wanted)
        .or_else(|| asset_response(INDEX_PAGE))
        .unwrap_or_else(missing_dashboard)
}

fn asset_response(path: &str) -> Option<Response> {
    let asset = WebAssets::get(path)?;
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    Some(
        (
            [(CONTENT_TYPE, mime.as_ref().to_string())],
            asset.data.into_owned(),
        )
            .into_response(),
    )
}

fn missing_dashboard() -> Response {
    (
        StatusCode::NOT_FOUND,
        "The dashboard was not built. Run the installer again.",
    )
        .into_response()
}
