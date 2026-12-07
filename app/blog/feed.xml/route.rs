//! `/blog/feed.xml`: the blog as RSS, built from [`crate::blog::POSTS`].

use coldforge::axum::http::header;
use coldforge::axum::response::IntoResponse;

pub async fn get() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "application/rss+xml; charset=utf-8")],
        crate::blog::feed(),
    )
}
