//! `heroimg://` protocol: hero and item pictures are downloaded once, then served from the cache.
//! A path is a hero slug, or `item.` followed by an item key.
use percent_encoding::percent_decode_str;
use tauri::http::{Request, Response, StatusCode};

use crate::data::api::Api;
use crate::data::cache::Cache;
use crate::data::repository::now;

/// Accepts only a bare hero slug, so the request can never pick an arbitrary URL.
fn target(path: &str) -> Option<(&'static str, String)> {
    let name = percent_decode_str(path.trim_start_matches('/'))
        .decode_utf8()
        .ok()?;
    let (folder, slug) = match name.strip_prefix("item.") {
        Some(rest) => ("items", rest),
        None => ("heroes", &*name),
    };
    let valid = !slug.is_empty()
        && slug.len() <= 64
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    valid.then(|| (folder, slug.to_string()))
}

/// Guards against empty or HTML replies being cached as a portrait forever.
fn is_png(bytes: &[u8]) -> bool {
    bytes.starts_with(b"\x89PNG\r\n\x1a\n")
}

pub async fn image(api: &Api, cache: &Cache, folder: &str, slug: &str) -> Option<Vec<u8>> {
    let key = format!("img:{folder}:{slug}");
    if let Ok(Some(entry)) = cache.get(&key) {
        if is_png(&entry.body) {
            return Some(entry.body);
        }
    }
    let bytes = api.image(folder, slug).await.ok().filter(|b| is_png(b))?;
    // A failed write only means the image is downloaded again next time.
    let _ = cache.put(&key, &bytes, now());
    Some(bytes)
}

pub async fn respond(api: &Api, cache: &Cache, request: Request<Vec<u8>>) -> Response<Vec<u8>> {
    let bytes = match target(request.uri().path()) {
        Some((folder, slug)) => image(api, cache, folder, &slug).await,
        None => None,
    };
    let (status, body) = match bytes {
        Some(body) => (StatusCode::OK, body),
        None => (StatusCode::NOT_FOUND, Vec::new()),
    };
    let mut response = Response::new(body);
    *response.status_mut() = status;
    if status == StatusCode::OK {
        response.headers_mut().insert(
            "Content-Type",
            tauri::http::HeaderValue::from_static("image/png"),
        );
    }
    response
}

#[cfg(test)]
mod tests {
    use super::{is_png, target};

    #[test]
    fn rejects_non_png_replies() {
        assert!(is_png(b"\x89PNG\r\n\x1a\nrest"));
        assert!(!is_png(b""));
        assert!(!is_png(b"<html>blocked</html>"));
    }

    #[test]
    fn accepts_only_slugs() {
        assert_eq!(target("/anti_mage"), Some(("heroes", "anti_mage".into())));
        assert_eq!(
            target("/item.ward_sentry"),
            Some(("items", "ward_sentry".into()))
        );
        for bad in [
            "/",
            "/item.",
            "/../x",
            "/%2E%2E%2Fx",
            "/a.png",
            "/https%3A%2F%2Fevil",
        ] {
            assert_eq!(target(bad), None, "{bad}");
        }
    }
}
