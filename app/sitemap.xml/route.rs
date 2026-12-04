//! `/sitemap.xml`, built from [`crate::seo::PAGES`].

use coldforge::axum::http::header;
use coldforge::axum::response::IntoResponse;

pub async fn get() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        crate::seo::sitemap(),
    )
}
