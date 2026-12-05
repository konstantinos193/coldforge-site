//! `/.well-known/security.txt` is served, complete, and not about to expire.

#![allow(clippy::unwrap_used, clippy::expect_used)] // Integration tests: panics are failures.

use std::time::{SystemTime, UNIX_EPOCH};

use coldforge::axum::body::{Body, to_bytes};
use coldforge::axum::http::{Request, StatusCode, header};
use tower::ServiceExt;

const DAY: u64 = 24 * 60 * 60;

async fn security_txt() -> String {
    let request = Request::get("/.well-known/security.txt")
        .body(Body::empty())
        .unwrap();
    let response = site::router().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let content_type = response.headers()[header::CONTENT_TYPE].to_str().unwrap();
    assert!(content_type.starts_with("text/plain"), "{content_type}");
    let body = to_bytes(response.into_body(), 1 << 16).await.unwrap();
    String::from_utf8(body.to_vec()).unwrap()
}

/// The values of every `Name: value` line with this name.
fn field<'a>(text: &'a str, name: &str) -> Vec<&'a str> {
    text.lines()
        .filter_map(|line| line.strip_prefix(name)?.strip_prefix(": "))
        .collect()
}

/// Seconds since 1970 for an RFC 3339 UTC date such as `2027-12-01T00:00:00Z`, at midnight.
fn unix_day(timestamp: &str) -> u64 {
    assert_eq!(timestamp.len(), 20, "{timestamp}");
    assert!(timestamp.ends_with("T00:00:00Z"), "{timestamp}");
    let year: i64 = timestamp[0..4].parse().unwrap();
    let month: i64 = timestamp[5..7].parse().unwrap();
    let day: i64 = timestamp[8..10].parse().unwrap();
    // Days from civil, Howard Hinnant's algorithm.
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    u64::try_from(days).unwrap() * DAY
}

#[test]
fn unix_day_matches_known_dates() {
    assert_eq!(unix_day("1970-01-01T00:00:00Z"), 0);
    assert_eq!(unix_day("2000-03-01T00:00:00Z"), 951_868_800);
    assert_eq!(unix_day("2027-12-01T00:00:00Z"), 1_827_619_200);
}

#[tokio::test]
async fn security_txt_has_the_required_fields() {
    let text = security_txt().await;
    let contacts = field(&text, "Contact");
    assert!(!contacts.is_empty(), "no Contact");
    for contact in contacts {
        assert!(contact.starts_with("https://"), "{contact}");
    }
    assert_eq!(field(&text, "Expires").len(), 1, "exactly one Expires");
    assert_eq!(
        field(&text, "Canonical"),
        ["https://coldforge.app/.well-known/security.txt"]
    );
}

/// RFC 9116 asks for an Expires under a year away. This fails a month ahead, so the date is
/// moved on before scanners start calling the file stale.
#[tokio::test]
async fn security_txt_does_not_expire_soon() {
    let text = security_txt().await;
    let expires = unix_day(field(&text, "Expires")[0]);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    assert!(
        expires > now + 30 * DAY,
        "security.txt expires within 30 days: set a new Expires, up to a year ahead"
    );
    assert!(
        expires < now + 366 * DAY,
        "Expires is more than a year away (RFC 9116 section 2.5.5)"
    );
}
