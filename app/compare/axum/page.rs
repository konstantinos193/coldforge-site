//! Coldforge next to plain Axum, for people who already know Axum.

use coldforge::prelude::*;

use crate::Route;
use crate::_components::ui::*;

/// What you need, how it is done in Axum, and in Coldforge.
const ROWS: [(&str, &str, &str); 7] = [
    ("A new page", "Write a handler, then add it to the router", "Add a page.rs to a folder"),
    ("HTML", "Pick a template crate", "The view! macro, checked by the compiler"),
    ("A link", "A string", "A Route variant: a wrong one does not compile"),
    ("A form", "The Form extractor; showing it again with errors is yours", "#[action] and Invalid: errors and input come back"),
    ("CSRF", "Add a crate or write it", "On for every action, with no switch to turn it off"),
    ("Static files", "ServeDir from tower-http", "public/, embedded in the binary"),
    ("Live reload", "Add a file watcher", "coldforge dev, with compiler errors in the browser"),
];

const AXUM: &str = r#"use axum::{Router, extract::{Path, State}, http::StatusCode, routing::get};

async fn room(
    Path(id): Path<u32>,
    State(state): State<AppState>,
) -> Result<RoomTemplate, StatusCode> {
    let room = state.room(id).ok_or(StatusCode::NOT_FOUND)?;
    Ok(RoomTemplate { room })
}

// And in main:
let app = Router::new()
    .route("/rooms/{id}", get(room))
    .with_state(state);"#;

const COLDFORGE: &str = r#"use coldforge::prelude::*;

use crate::{AppState, Route};

#[page]
async fn page(
    Path(id): Path<u32>,
    State(state): State<AppState>,
) -> Result<View> {
    let room = state.room(id).ok_or_else(Error::not_found)?;
    Ok(view! {
        <h1>{&room.name}</h1>
        <a href={Route::Rooms}>"All rooms"</a>
    })
}"#;

#[page]
fn page() -> View {
    view! {
        <main class="blog">
            <article class="prose post">
                <p class="crumbs"><a href={Route::Compare}>"Compare"</a> <span>"/"</span> "Axum"</p>
                <h1>"Coldforge vs Axum"</h1>
                <p class="lede">
                    "Coldforge is built on Axum, so this is not either-or. Use plain Axum for an "
                    "API. Use Coldforge when the server also renders pages and handles forms, and "
                    "you would otherwise assemble that from several crates."
                </p>

                <h2 id="difference">"What Coldforge adds to Axum"</h2>
                <div class="table">
                    <table>
                        <thead><tr><th>"You need"</th><th>"With Axum"</th><th>"With Coldforge"</th></tr></thead>
                        <tbody>
                            {ROWS.iter().map(|(need, axum, ours)| view! {
                                <tr><td>{*need}</td><td>{*axum}</td><td>{*ours}</td></tr>
                            }).collect::<Vec<_>>()}
                        </tbody>
                    </table>
                </div>

                <h2 id="same-page">"The same page in both"</h2>
                <p>
                    "One room, by its id, or a 404. In Axum, with a template crate that "
                    "renders " <code>"RoomTemplate"</code> ":"
                </p>
                <Code file="src/main.rs" code={AXUM} />
                <p>
                    "In Coldforge, where "
                    <a href={Route::DocsRouting}>"the folder is the route"</a>
                    " and nothing is registered:"
                </p>
                <Code file="app/rooms/[id]/page.rs" code={COLDFORGE} />

                <h2 id="same">"What stays the same"</h2>
                <ul>
                    <li>
                        "Extractors. " <code>"Path"</code> ", " <code>"Query"</code> ", "
                        <code>"State"</code> " and your own work in pages, layouts and actions."
                    </li>
                    <li>
                        "Handlers. A " <code>"route.rs"</code> " holds "
                        <a href={Route::DocsRouteHandlers}>"ordinary Axum handlers"</a>
                        ", for the JSON endpoints and webhooks every app ends up with."
                    </li>
                    <li>
                        "The router. " <code>"router()"</code> " returns a normal Axum router, so "
                        <a href={Route::DocsTesting}>"tests call it without a server"</a> "."
                    </li>
                    <li>"The stack. Tokio, Tower and serde are underneath, unchanged."</li>
                </ul>

                <h2 id="stay">"When plain Axum is enough"</h2>
                <ul>
                    <li>"The server only speaks JSON, or gRPC through Tonic."</li>
                    <li>"You already have a template setup you like, and few forms."</li>
                    <li>"You need years of production use behind it. Coldforge reached 0.1 in December 2026; Axum is used everywhere."</li>
                </ul>
                <p>
                    "Still choosing the router itself? "
                    <a href={Route::CompareAxumVsActixWeb}>"How Axum and Actix Web differ"</a>
                    ", from middleware to tests."
                </p>

                <h2 id="switch">"When to try Coldforge"</h2>
                <ul>
                    <li>
                        "Most of your handlers return HTML, and the forms need validation messages: "
                        <a href={Route::DocsActions}>"server actions"</a> " remove that code."
                    </li>
                    <li>
                        "People sign in: " <a href={Route::DocsSessions}>"encrypted cookie sessions"</a>
                        " are built in, with no store to run."
                    </li>
                    <li>
                        "You want one file to deploy, with "
                        <a href={Route::DocsDeploying}>"the styles and images inside the binary"</a> "."
                    </li>
                </ul>
                <p>
                    "Comparing more widely? See "
                    <a href={Route::Compare}>"eight Rust web frameworks side by side"</a>
                    ", or start with " <a href={Route::Docs}>"your first Coldforge project"</a> "."
                </p>
            </article>
        </main>
    }
}
