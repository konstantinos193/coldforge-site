use coldforge::prelude::*;

use crate::_components::ui::*;
use crate::highlight::Lang;
use crate::{GITHUB, Route};

const PAGE: &str = r#"use coldforge::prelude::*;

use crate::{AppState, Route};

#[page(static)]
async fn page(
    Path(id): Path<u32>,
    State(state): State<AppState>,
) -> Result<View> {
    let room = state.room(id).ok_or_else(Error::not_found)?;
    Ok(view! {
        <h1>{&room.name}</h1>
        <p>{&room.description}</p>
        <a href={Route::Rooms}>"All rooms"</a>
    })
}"#;

const ROUTING_TREE: &[TreeRow] = &[
    (0, "app", true, false),
    (1, "layout.rs", false, false),
    (1, "rooms", true, false),
    (2, "[id]", true, false),
    (3, "page.rs", false, true),
];

/// This site's own handshake, as OpenSSL 3.5 reports it.
const HANDSHAKE: &str = "openssl s_client -connect coldforge.app:443 \\
  -groups X25519MLKEM768 </dev/null | grep -E 'group|Cipher is'
Negotiated TLS1.3 group: X25519MLKEM768
New, TLSv1.3, Cipher is TLS_AES_128_GCM_SHA256";

/// Smaller features: title, one line, and where to read more.
fn features() -> [(&'static str, &'static str, String); 5] {
    [
        (
            "Parallel layouts",
            "Every layout and the page of a route load at the same time. No request waterfalls.",
            format!("{}#layouts", Route::DocsRouting),
        ),
        (
            "Metadata",
            "Titles, descriptions and Open Graph tags merge from the outer layout down to the page.",
            format!("{}#metadata", Route::DocsRouting),
        ),
        (
            "Middleware",
            "Reject, redirect or rewrite any request before it reaches a route, in plain Axum.",
            format!("{}#middleware", Route::DocsRouting),
        ),
        (
            "Typed components",
            "Components are functions with props, checked by the compiler. Everything in view! \
             is HTML-escaped unless you mark it as trusted.",
            Route::DocsComponents.href(),
        ),
        (
            "Rust islands",
            "Interactive parts compiled to WebAssembly. They load when needed, show and repeat \
             parts of the page, and call server actions with checked types.",
            Route::DocsIslands.href(),
        ),
    ]
}

/// What sits at the top of a foundation card: the crate's own logo where it
/// has one, a two-letter monogram where it does not (Axum and serde have none).
enum Badge {
    Logo(&'static str),
    Monogram(&'static str),
}

fn badge(badge: &Badge) -> View {
    match badge {
        Badge::Logo(src) => view! {
            <span class="mono"><img src={*src} alt="" width="24" height="22" loading="lazy" /></span>
        },
        Badge::Monogram(text) => view! { <span class="mono">{*text}</span> },
    }
}

const FOUNDATION: [(Badge, &str, &str, &str); 3] = [
    (
        Badge::Monogram("Ax"),
        "Axum",
        "The router underneath. Pages, layouts and actions take Axum extractors as they are.",
        "https://docs.rs/axum",
    ),
    (
        Badge::Logo("/tokio.svg"),
        "Tokio",
        "The async runtime. The layouts and page of a route run concurrently on it.",
        "https://tokio.rs",
    ),
    (
        Badge::Monogram("Sd"),
        "serde",
        "Form input and action arguments are plain serde types, validated in plain Rust.",
        "https://serde.rs",
    ),
];

/// The comparisons, for people still choosing: page, title, the short answer.
const COMPARISONS: [(Route, &str, &str); 3] = [
    (
        Route::Compare,
        "Rust web frameworks compared",
        "Axum, Actix Web, Leptos, Dioxus, Topcoat and more: which one fits which job.",
    ),
    (
        Route::CompareLeptos,
        "Coldforge or Leptos",
        "Plain HTML with islands, or a reactive app that runs in the browser.",
    ),
    (
        Route::CompareNextjs,
        "Coming from Next.js",
        "The app folder, layouts and server actions you know. No React, no Node.",
    ),
];

/// Measured results, for visitors who want proof before the docs: figure, what it means, post.
const MEASURED: [(Route, &str, &str); 2] = [
    (
        Route::BlogPagesWithoutJavascript,
        "0 KB of JavaScript",
        "A text-only page in Next.js ships 449.6 KB of JavaScript. The same page in Coldforge \
         ships none: 0.8 KB in all, HTML and CSS.",
    ),
    (
        Route::BlogStreamingMeasured,
        "0.10 s to first paint",
        "A post waiting on slow comments leaves the tab blank for 2.23 s. Streamed with \
         <Await>, the article is on screen in 0.10 s.",
    ),
];

#[page(static)]
fn page() -> View {
    view! {
        <main class="home">
            <section class="hero">
                <img class="hero-mark" src="/mark.svg" alt="" width="600" height="570" fetchpriority="high" />
                <a class="announce" href={Route::BlogColdforge009}>
                    <span class="announce-tag">"New"</span>
                    "0.0.9: npm components and HTML hot reload"
                </a>
                <h1>"Pages, layouts and server actions," <br /> "in one Rust binary"</h1>
                <p class="hero-lede">
                    "If you know the " <a href={Route::CompareNextjs}>"Next.js App Router"</a>
                    ", you already know how Coldforge works: an app/ folder becomes typed routes, "
                    "every page renders to HTML on the server, and forms post to server actions. "
                    <strong>"No Node in production"</strong> " and "
                    <strong>"no JavaScript"</strong> " unless you ask for it."
                </p>
                <div class="hero-actions">
                    <a class="button light" href={Route::Docs}>"Get started"</a>
                    <Command command="coldforge new my-app" />
                </div>
            </section>

            <section class="section">
                <h2 class="section-title">"Everything you need for" <br /> "server-rendered apps"</h2>

                <div class="cards">
                    <a class="card" href={Route::DocsRouting}>
                        <div class="card-visual">
                            <FileTree rows={ROUTING_TREE} url="/rooms/1" />
                        </div>
                        <h3>"File-system routing"</h3>
                        <p>"Folders become URLs. Dynamic segments, catch-alls, route groups and nested layouts, all from app/."</p>
                    </a>
                    <a class="card" href={format!("{}#typed-links", Route::DocsRouting)}>
                        <div class="card-visual">
                            <div class="mini-code">
                                <code>
                                    <span class="tok-tag">"<a"</span> " href={" <span class="tok-type">"Route"</span>
                                    "::" <span class="tok-type">"RoomsId"</span> " { " <span class="squiggle">"idd"</span> ": "
                                    <span class="tok-num">"1"</span> " }}>"
                                </code>
                                <div class="mini-error">
                                    <strong>"error[E0559]"</strong>
                                    ": variant `Route::RoomsId` has no field named `idd`"
                                </div>
                            </div>
                        </div>
                        <h3>"Typed links"</h3>
                        <p>"Every page gets a Route variant. A broken link or a missing parameter is a compile error, not a 404."</p>
                    </a>
                    <a class="card" href={Route::DocsActions}>
                        <div class="card-visual">
                            <div class="flow">
                                <div class="flow-step"><span class="tok-tag">"<form"</span> " method=" <span class="tok-str">"\"post\""</span> ">"</div>
                                <span class="flow-line"></span>
                                <div class="flow-step accent">"POST /_cf/action/42adbdff"</div>
                                <span class="flow-line"></span>
                                <div class="flow-step">"303 See Other"</div>
                            </div>
                        </div>
                        <h3>"Server actions"</h3>
                        <p>"Forms post to #[action] functions with CSRF protection, field errors and redirects. JavaScript optional."</p>
                    </a>
                </div>

                <div class="features">
                    {features().into_iter().map(|(title, text, href)| view! {
                        <a class="feature" href={href}>
                            <h3>{title}</h3>
                            <p>{text}</p>
                        </a>
                    }).collect::<Vec<_>>()}
                    <a class="feature highlight" href={Route::DocsCli}>
                        <h3 class="big">"coldforge dev"</h3>
                        <p>"Rebuild on save, live reload, and compiler errors right in the browser."</p>
                    </a>
                </div>
            </section>

            <section class="section split">
                <div class="split-text">
                    <h2 class="section-title">"A page is an" <br /> "async function"</h2>
                    <p>
                        "Arguments are Axum extractors. The folder rooms/[id] and the "
                        <code>"Path<u32>"</code> " extractor give you "
                        <code>"Route::RoomsId { id: u32 }"</code> ", checked everywhere you link to it."
                    </p>
                    <p>
                        "The layouts around it render at the same time, then everything streams out "
                        "as plain HTML."
                    </p>
                    <a class="text-link" href={Route::DocsRouting}>"Learn about routing"</a>
                </div>
                <Code file="app/rooms/[id]/page.rs" code={PAGE} />
            </section>

            <section class="section split">
                <div class="split-text">
                    <h2 class="section-title">"Post-quantum HTTPS," <br /> "built in"</h2>
                    <p>
                        "Traffic recorded today can be decrypted once quantum computers are big "
                        "enough. Coldforge serves HTTPS with " <code>"X25519MLKEM768"</code>
                        ", the hybrid of ML-KEM and X25519 standardised in RFC 10024, which "
                        "current browsers choose. One feature flag, no proxy needed."
                    </p>
                    <p>
                        "Sessions and CSRF tokens use 256-bit symmetric keys, which quantum "
                        "computers do not break. This site is served the same way."
                    </p>
                    <a class="text-link" href={Route::DocsEncryption}>"Read about post-quantum HTTPS"</a>
                </div>
                <Code lang={Lang::Shell} file="Terminal" code={HANDSHAKE} />
            </section>

            <section class="section">
                <h2 class="section-title">"Built on crates" <br /> "you already know"</h2>
                <div class="foundation">
                    {FOUNDATION.iter().map(|(mark, name, text, href)| view! {
                        <a class="card plain" href={*href}>
                            {badge(mark)}
                            <h3>{*name}</h3>
                            <p>{*text}</p>
                        </a>
                    }).collect::<Vec<_>>()}
                </div>
                <a class="text-link" href={Route::CompareAxum}>"What Coldforge adds to Axum"</a>
            </section>

            <section class="section">
                <h2 class="section-title">"Measured," <br /> "not promised"</h2>
                <div class="foundation two">
                    {MEASURED.iter().map(|(route, title, text)| view! {
                        <a class="card plain" href={route.clone()}>
                            <h3>{*title}</h3>
                            <p>{*text}</p>
                        </a>
                    }).collect::<Vec<_>>()}
                </div>
            </section>

            <section class="section">
                <h2 class="section-title">"Is it the right" <br /> "Rust framework for you?"</h2>
                <div class="foundation">
                    {COMPARISONS.iter().map(|(route, title, text)| view! {
                        <a class="card plain" href={route.clone()}>
                            <h3>{*title}</h3>
                            <p>{*text}</p>
                        </a>
                    }).collect::<Vec<_>>()}
                </div>
            </section>

            <section class="closing">
                <h2>"Start forging."</h2>
                <p>"Install the CLI, create a project, and watch your first page reload as you save."</p>
                <div class="hero-actions">
                    <a class="button light" href={Route::Docs}>"Get started"</a>
                    <a class="button dark" href={GITHUB}>"Star on GitHub"</a>
                </div>
            </section>
        </main>
    }
}
