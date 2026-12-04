//! `/llms.txt`: an index of the docs for AI assistants, built from [`crate::seo::PAGES`].

use coldforge::axum::http::header;
use coldforge::axum::response::IntoResponse;

pub async fn get() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        crate::seo::llms_txt(),
    )
}
