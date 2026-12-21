//! Axum next to Actix Web, for people choosing between the two. Facts come from their READMEs,
//! docs.rs, actix.rs and crates.io; the hub's `CHECKED` date covers the versions here too.

use coldforge::prelude::*;

use crate::Route;
use crate::_components::ui::*;

/// The question, the answer for Axum, and for Actix Web.
const ROWS: [(&str, &str, &str); 10] = [
    ("Latest stable", "0.8.9, with a breaking 0.9 in progress", "4.23.0, on the 4.x line"),
    ("Maintained by", "The Tokio project", "The Actix organization"),
    ("Routes", "Router::route, no macros", "Attribute macros like #[get], or App::route"),
    ("Middleware", "Tower layers, shared with Hyper and Tonic", "Its own Transform trait, with wrap and from_fn"),
    ("Shared state", "State and with_state, checked at compile time", "web::Data and app_data, checked when the request runs"),
    ("WebSockets", "Built in, behind the ws feature", "The actix-ws crate"),
    ("HTTP/2", "The http2 feature, off by default", "Supported"),
    ("HTTPS", "Not in the crate: official examples with rustls, or a proxy", "rustls or OpenSSL through features"),
    ("Tests", "Call the router as a Tower service", "actix_web::test with TestRequest"),
    ("Minimum Rust", "1.80", "1.89"),
];

const AXUM: &str = r#"use axum::{Router, extract::Path, routing::get};

async fn room(Path(id): Path<u32>) -> String {
    format!("Room {id}")
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/rooms/{id}", get(room));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}"#;

const ACTIX: &str = r#"use actix_web::{App, HttpServer, get, web};

#[get("/rooms/{id}")]
async fn room(id: web::Path<u32>) -> String {
    format!("Room {}", id.into_inner())
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| App::new().service(room))
        .bind(("127.0.0.1", 3000))?
        .run()
        .await
}"#;

const AXUM_MIDDLEWARE: &str = r#"use axum::{extract::Request, middleware::{self, Next}, response::Response};

async fn timing(request: Request, next: Next) -> Response {
    let start = std::time::Instant::now();
    let response = next.run(request).await;
    tracing::info!(elapsed = ?start.elapsed());
    response
}

let app = Router::new()
    .route("/rooms/{id}", get(room))
    .layer(middleware::from_fn(timing));"#;

const ACTIX_MIDDLEWARE: &str = r#"use actix_web::{
    Error, body::MessageBody,
    dev::{ServiceRequest, ServiceResponse},
    middleware::{Next, from_fn},
};

async fn timing(
    request: ServiceRequest,
    next: Next<impl MessageBody>,
) -> Result<ServiceResponse<impl MessageBody>, Error> {
    let start = std::time::Instant::now();
    let response = next.call(request).await?;
    log::info!("{:?}", start.elapsed());
    Ok(response)
}

App::new().wrap(from_fn(timing)).service(room)"#;

#[page]
fn page() -> View {
    view! {
        <main class="blog">
            <article class="prose post">
                <p class="crumbs"><a href={Route::Compare}>"Compare"</a> <span>"/"</span> "Axum vs Actix Web"</p>
                <h1>"Axum vs Actix Web"</h1>
                <p class="lede">
                    "Both are fast, mature and fine for production. Pick Axum if you want the "
                    "Tower ecosystem and the frameworks built on it. Pick Actix Web if you prefer "
                    "route macros, its own middleware and HTTPS without extra crates. The choice "
                    "rarely decides how fast your app is."
                </p>
                <Note>
                    <p>
                        <strong>"Who is writing: "</strong>
                        "we make Coldforge, which is built on Axum. Neither project is ours, and "
                        "every fact below links back to where it came from."
                    </p>
                </Note>

                <h2 id="difference">"The differences that matter"</h2>
                <div class="table">
                    <table>
                        <thead><tr><th>"Question"</th><th>"Axum"</th><th>"Actix Web"</th></tr></thead>
                        <tbody>
                            {ROWS.iter().map(|(question, axum, actix)| view! {
                                <tr><td>{*question}</td><td>{*axum}</td><td>{*actix}</td></tr>
                            }).collect::<Vec<_>>()}
                        </tbody>
                    </table>
                </div>
                <p>
                    "Sources: the "
                    <a href="https://docs.rs/axum/latest/axum/">"Axum docs"</a> " and "
                    <a href="https://github.com/tokio-rs/axum/blob/main/axum/CHANGELOG.md">"changelog"</a>
                    ", the " <a href="https://actix.rs/docs/">"Actix Web docs"</a> " and "
                    <a href="https://github.com/actix/actix-web/blob/main/actix-web/README.md">"README"</a>
                    ", and crates.io for versions, checked on 13 December 2026."
                </p>

                <h2 id="same-handler">"The same handler in both"</h2>
                <p>"One route with a path parameter, and a server on port 3000. In Axum:"</p>
                <Code file="src/main.rs" code={AXUM} />
                <p>"In Actix Web:"</p>
                <Code file="src/main.rs" code={ACTIX} />
                <p>
                    "The shape is close. Axum registers every route in one place; Actix Web lets "
                    "the route sit on the function. Both take extractors as arguments and return "
                    "anything that becomes a response."
                </p>

                <h2 id="middleware">"Middleware: Tower or Actix's own"</h2>
                <p>
                    "This is the difference that lasts. Axum has no middleware system of its own: "
                    "it uses Tower's " <code>"Service"</code> " and " <code>"Layer"</code>
                    ", so timeouts, tracing, compression and CORS come from "
                    <a href="https://github.com/tower-rs/tower-http">"tower-http"</a>
                    " and work the same in Hyper and Tonic. Actix Web has its own "
                    <code>"Transform"</code> " trait, a Logger in the crate, and CORS and sessions as "
                    "crates of the same project, actix-cors and actix-session."
                </p>
                <p>"A timing middleware in Axum:"</p>
                <Code file="src/main.rs" code={AXUM_MIDDLEWARE} />
                <p>"And in Actix Web, with " <code>"from_fn"</code> ":"</p>
                <Code file="src/main.rs" code={ACTIX_MIDDLEWARE} />
                <p>
                    "Middleware written for one does not run in the other. If you already use "
                    "Tower somewhere, that alone points to Axum."
                </p>

                <h2 id="runtime">"Runtime and workers"</h2>
                <p>
                    "Axum is built for Tokio and Hyper, and its docs say runtime independence is "
                    "not a goal. Actix Web runs on actix-rt over Tokio and starts "
                    <a href="https://actix.rs/docs/server/">"one worker per physical CPU"</a>
                    ". In both, blocking work in a handler holds up other requests: move it to "
                    <code>"spawn_blocking"</code> " or a thread pool."
                </p>

                <h2 id="speed">"Which one is faster?"</h2>
                <p>
                    "Both rank near the top of "
                    <a href="https://www.techempower.com/benchmarks/">"TechEmpower's benchmarks"</a>
                    ", and their results there swing more with the database driver than with the "
                    "framework. For a real app the queries, the serialization and the middleware "
                    "you add cost far more than the router. Measure your own handlers before "
                    "letting speed decide."
                </p>

                <h2 id="choose-axum">"Choose Axum if"</h2>
                <ul>
                    <li>"You want Tower middleware, or already run Hyper or Tonic."</li>
                    <li>"You prefer plain functions and one place that lists every route."</li>
                    <li>
                        "You may grow into a framework built on it: Loco, Dioxus fullstack, "
                        "Leptos (which also runs on Actix Web), or Coldforge."
                    </li>
                </ul>

                <h2 id="choose-actix">"Choose Actix Web if"</h2>
                <ul>
                    <li>"You like routes declared on the handler with macros."</li>
                    <li>"You want HTTPS in the server, and sessions and CORS from the same project."</li>
                    <li>"Your team already knows it: its 4.x line has been stable for years."</li>
                </ul>

                <h2 id="pages">"If the server renders pages"</h2>
                <p>
                    "Both are routers, not page frameworks: HTML templates, forms and their "
                    "validation, and CSRF are yours to assemble. "
                    <a href={Route::CompareAxum}>"Coldforge adds those on top of Axum"</a>
                    ", with folders for routes and forms that work without JavaScript. It is "
                    "young (0.1 came out in December 2026), so weigh that. "
                    <a href={Route::Compare}>"All the Rust web frameworks we compared"</a>
                    " covers the rest, and if the browser should run the app instead, "
                    <a href={Route::CompareLeptosVsDioxus}>"compare Leptos and Dioxus"</a> "."
                </p>
            </article>
        </main>
    }
}
