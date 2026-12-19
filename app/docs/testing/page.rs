use coldforge::prelude::*;

use crate::Route;
use crate::_components::ui::*;
use crate::highlight::Lang;

const TOC: &[(&str, &str)] = &[
    ("setup", "Setup"),
    ("pages", "Testing a page"),
    ("forms", "Testing a form"),
    ("compile-errors", "What the compiler covers"),
];

const CARGO: &str = r#"[dev-dependencies]
tower = { version = "0.5", features = ["util"] }
serde_urlencoded = "0.7""#;

const PAGE: &str = r#"use coldforge::axum::body::{Body, to_bytes};
use coldforge::axum::http::{Request, StatusCode};
use my_app::AppState;
use tower::ServiceExt;

async fn get(path: &str) -> (StatusCode, String) {
    let app = my_app::router().with_state(AppState::demo());
    let request = Request::get(path).body(Body::empty()).unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

#[tokio::test]
async fn room_page_shows_the_room() {
    let (status, html) = get("/rooms/1").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("<h3>Garden room</h3>"), "{html}");
}"#;

const FORM: &str = r#"// 1. Load the page as a browser would, and keep the cookie it sets.
let page = get(&state, "/rooms/1", None).await;
let set_cookie = page.set_cookie.unwrap();
let cookie = set_cookie.split(';').next().unwrap(); // name=value, without the attributes

// 2. Send the form back with its hidden fields.
let fields = [
    ("_cf_csrf", hidden(&page.html, "_cf_csrf")),
    ("_cf_page", hidden(&page.html, "_cf_page")),
    ("name", "Ada".to_owned()),
    ("nights", "3".to_owned()),
];
let request = Request::post(action(&page.html))
    .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
    .header(header::COOKIE, cookie)
    .body(Body::from(serde_urlencoded::to_string(fields).unwrap()))
    .unwrap();

// 3. Both a good and a bad post answer 303. A bad one keeps the post in the session
//    cookie, and the page it goes back to answers 422 with the field errors.
let reply = send(&state, request).await;
assert_eq!(reply.status, StatusCode::SEE_OTHER);"#;

const RUN: &str = "cargo test -p my_app";

#[page(static)]
fn page() -> View {
    view! {
        <DocPage section="Building your app" title="Testing" toc={TOC}
            prev={Some((Route::DocsStreaming, "Streaming and caching"))}
            next={Some((Route::DocsConfiguration, "Configuration"))}>
            <p class="lede">
                "The generated " <code>"router()"</code> " is a normal Axum router, so tests send "
                "it requests directly. No server, no port and no browser."
            </p>

            <h2 id="setup">"Setup"</h2>
            <p>
                "Integration tests live in tests/ as usual. Add tower for " <code>"oneshot"</code>
                ", and serde_urlencoded if you test forms."
            </p>
            <Code lang={Lang::Toml} file="Cargo.toml" code={CARGO} />
            <Code lang={Lang::Shell} file="Terminal" code={RUN} />

            <h2 id="pages">"Testing a page"</h2>
            <p>
                "Build the router with test state, send one request, and check the status and the "
                "HTML. Layouts and metadata run exactly as they do in production."
            </p>
            <Code file="tests/routes.rs" code={PAGE} />

            <h2 id="forms">"Testing a form"</h2>
            <p>
                "Actions check a CSRF token, so a test posts the way a browser with JavaScript "
                "turned off does: load the page, keep the " <code>"cf_csrf"</code> " cookie (over HTTPS it is "
                <code>"__Host-cf_csrf"</code> "), and "
                "send the form back with its hidden fields. The hello example's "
                <code>"tests/booking.rs"</code> " has the small helpers used here."
            </p>
            <Code file="tests/booking.rs" code={FORM} />
            <p>
                "The same approach tests the failure paths: a missing cookie or a token from "
                "another session answers 403. Invalid input answers 303 back to the form's page "
                "and sets the session cookie; fetch that page with both cookies, joined as "
                <code>"cf_csrf=...; cf_session=..."</code> ", to get the 422 and the field "
                "errors. Actions are rate limited at a burst of 20 posts per visitor, so a test "
                "that posts many times from one client can meet a 429."
            </p>

            <h2 id="compile-errors">"What the compiler covers"</h2>
            <p>
                "Some mistakes never reach a test. "
                <a href={format!("{}#typed-links", Route::DocsRouting)}>"Broken links"</a>
                ", wrong route parameters, "
                <a href={format!("{}#components", Route::DocsComponents)}>"unknown component props"</a>
                " and forms pointed at something that is not an action all fail "
                "to compile, so tests can focus on behaviour."
            </p>
        </DocPage>
    }
}
