//! The home page. It leads with what Coldforge is, shows real code and measured numbers, says
//! what it does not do, and sends each kind of visitor to the page written for them.
//!
//! Code samples are wrapped to 46 columns so they fit a 390 px phone without scrolling.

use coldforge::prelude::*;

use crate::highlight::{Lang, highlight};
use crate::{GITHUB, Route};

/// This site's own repository, for "read the source of this page".
const SITE_SOURCE: &str = "https://github.com/konstantinos193/coldforge-site";

/// The home page's HTML stays under this many KB before compression. `tests/pages.rs` checks it.
const HOME_KB: usize = 20;

/// A command and what it prints, for the terminal blocks. A command may continue with `\`.
type Run = (&'static str, &'static str);

const INSTALL: [Run; 3] = [
    ("cargo install coldforge-cli", ""),
    ("coldforge new my-app && cd my-app", ""),
    ("coldforge dev", ""),
];

/// Commands anyone can run against this site, and what they print.
const CHECKS: [Run; 2] = [
    (
        "curl -s https://coldforge.app/ \\\n    | grep -o '<script[^>]*>'",
        "<script type=\"application/ld+json\">",
    ),
    (
        "openssl s_client \\\n    -connect coldforge.app:443 \\\n    -groups X25519MLKEM768 </dev/null \\\n    | grep group",
        "Negotiated TLS1.3 group: X25519MLKEM768",
    ),
];

const ACTION: &str = r#"#[action]
async fn subscribe(
    Form(form): Form<Subscribe>,
) -> Result<Redirect> {
    newsletter::add(&form.email).await?;
    Ok(Redirect::back())
}

// A plain form. Works with JavaScript off.
view! {
    <ActionForm action={subscribe}>
        <input type="email" name="email"
            required />
        <button>"Subscribe"</button>
    </ActionForm>
}"#;

const NEXT_PAGE: &str = r#"export default async function Page({
  params,
}) {
  const { id } = await params;
  const room = await getRoom(Number(id));
  if (!room) notFound();
  return (
    <>
      <h1>{room.name}</h1>
      <p>{room.description}</p>
      <Link href="/rooms">All rooms</Link>
    </>
  );
}"#;

const RUST_PAGE: &str = r#"#[page]
async fn page(
    Path(id): Path<u32>,
    State(state): State<AppState>,
) -> Result<View> {
    let room = state
        .room(id)
        .ok_or_else(Error::not_found)?;
    Ok(view! {
        <h1>{&room.name}</h1>
        <p>{&room.description}</p>
        <a href={Route::Rooms}>"All rooms"</a>
    })
}"#;

/// Each Next.js App Router convention and its name in Coldforge.
const MAPPING: [(&str, &str); 7] = [
    ("app/page.tsx", "app/page.rs"),
    ("layout.tsx", "layout.rs"),
    ("route.ts", "route.rs"),
    ("not-found.tsx", "not_found.rs"),
    ("generateMetadata", "metadata()"),
    ("'use server'", "#[action]"),
    ("'use client'", "#[island], compiled to WebAssembly"),
];

/// What Next.js has that Coldforge does not, said plainly.
const DOES_NOT: [(&str, &str); 5] = [
    ("Image optimisation", "Not planned for 0.1."),
    (
        "Edge and serverless",
        "Not planned for 0.1. Coldforge runs as one long-lived process.",
    ),
    (
        "Client-side navigation",
        "Links load the next page from the server.",
    ),
    (
        "Instant reloads",
        "Every save recompiles the app, which takes seconds. Next.js swaps one module.",
    ),
    (
        "A stable API",
        "It is pre-alpha. Expect breaking changes between releases.",
    ),
];

/// A code sample in a square frame, with its file name and whose code it is. Orange marks
/// Coldforge on this page, so a sample from another framework gets a grey label.
fn panel(file: &'static str, note: &'static str, ours: bool, code: &'static str) -> View {
    let (lang, note_class) = if ours {
        (Lang::Rust, "forge-code-note")
    } else {
        (Lang::Plain, "forge-code-note cold")
    };
    view! {
        <figure class="forge-code">
            <figcaption><span>{file}</span><span class={note_class}>{note}</span></figcaption>
            <pre><code>{highlight(code, lang)}</code></pre>
        </figure>
    }
}

/// A terminal: each command after an orange prompt, its output under it in grey.
fn terminal(class: &'static str, runs: &'static [Run]) -> View {
    view! {
        <pre class={class}><code>
            {runs.iter().enumerate().map(|(i, (command, output))| view! {
                {(i > 0 && !output.is_empty()).then_some("\n")}
                {(i > 0).then_some("\n")}
                <span class="forge-prompt">"$ "</span>{*command}
                {(!output.is_empty()).then(|| view! { "\n" <span class="forge-out">{*output}</span> })}
            }).collect::<Vec<_>>()}
        </code></pre>
    }
}

/// One row of a plain list of links: a short label on the left, where it goes on the right.
fn link_row(label: &'static str, text: &'static str, route: Route) -> View {
    view! {
        <a class="forge-row" href={route}>
            <span class="forge-row-label">{label}</span>
            <span>{text}</span>
        </a>
    }
}

#[page(static)]
fn page() -> View {
    let posts = crate::blog::POSTS.iter().take(3).map(|post| {
        let title = crate::seo::page(&post.route.href()).map_or("", |page| page.heading);
        view! {
            <a class="forge-row" href={post.route.clone()}>
                <span class="forge-row-label">{post.date}</span>
                <span>{title}</span>
            </a>
        }
    });
    view! {
        <main class="forge">
            <div class="forge-band"></div>

            <section class="forge-wrap forge-hero">
                <p class="forge-release">
                    <span class="forge-prompt">"$"</span>
                    " 0.0.9: npm components and HTML hot reload. "
                    <a class="forge-link" href={Route::BlogColdforge009}>"Release notes"</a>
                </p>
                <div class="forge-split">
                    <div class="forge-hero-text">
                        <h1>"Server-rendered web apps in Rust. " <span>"No JavaScript unless you add it."</span></h1>
                        <p class="forge-lead">
                            "Files in " <code>"app/"</code> " become " <a class="forge-link" href={Route::DocsRouting}>"typed routes"</a>
                            ", pages render to HTML on the server, and the app compiles into "
                            <a class="forge-link" href={Route::DocsDeploying}>"one binary"</a>
                            ". A link to a missing page will not compile."
                        </p>
                        <p class="forge-body">
                            "Coming from the " <a class="forge-link" href={Route::CompareNextjs}>"Next.js App Router"</a>
                            "? You already know the folder layout."
                        </p>
                        <div class="forge-actions">
                            <a class="forge-button" href={Route::Docs}>"Read the install guide"</a>
                            <a class="forge-button ghost" href={Route::Compare}>"Compare Rust frameworks"</a>
                        </div>
                    </div>
                    <div class="forge-hero-code">
                        {panel("app/newsletter/page.rs", "works without JavaScript", true, ACTION)}
                        {terminal("forge-term", &INSTALL)}
                        <p class="forge-small">"Needs Rust 1.100 or newer. The first install compiles the CLI from source."</p>
                    </div>
                </div>
            </section>

            <section class="forge-wrap">
                <figure class="forge-chart">
                    <figcaption>
                        <strong>"JavaScript sent with a two-line about page"</strong>
                        <span>"Production builds served locally, 14 December 2026"</span>
                    </figcaption>
                    <div class="forge-measure">
                        <div class="forge-measure-head"><span>"Next.js 16.5.1"</span><strong>"449.6 KB"</strong></div>
                        <div class="forge-track"><span class="forge-fill"></span></div>
                    </div>
                    <div class="forge-measure ours">
                        <div class="forge-measure-head"><span>"Coldforge"</span><strong>"0 KB"</strong></div>
                        <div class="forge-track"><span class="forge-fill"></span></div>
                        <p>"Nothing to download. The whole page, HTML and CSS, is 0.8 KB gzipped."</p>
                    </div>
                    <p class="forge-chart-foot">
                        "Where Next.js won: on a page with one counter button it painted first, 300 ms "
                        "against 616 ms. The Coldforge button answered a click first, 957 ms against "
                        "1,327 ms (Slow 4G, CPU slowed 4 times, median of 7 runs). "
                        <a class="forge-link" href={Route::BlogPagesWithoutJavascript}>"Every file both frameworks sent"</a>
                    </p>
                </figure>
            </section>

            <section class="forge-wrap forge-section">
                <h2>"If you know the App Router, you know where the files go"</h2>
                <p class="forge-sub">
                    "The same room page in both. What changes is what ships: HTML from one Rust "
                    "process, instead of a Node server and a React bundle."
                </p>
                <div class="forge-pair">
                    {panel("app/rooms/[id]/page.tsx", "Next.js", false, NEXT_PAGE)}
                    {panel("app/rooms/[id]/page.rs", "Coldforge", true, RUST_PAGE)}
                </div>
                <div class="forge-table">
                    <table>
                        <thead><tr><th>"Next.js"</th><th>"Coldforge"</th></tr></thead>
                        <tbody>
                            {MAPPING.iter().map(|(next, ours)| view! {
                                <tr><td>{*next}</td><td>{*ours}</td></tr>
                            }).collect::<Vec<_>>()}
                        </tbody>
                    </table>
                </div>
                <p><a class="forge-link" href={Route::CompareNextjs}>"The full comparison with Next.js, including what you give up"</a></p>
            </section>

            <section class="forge-wrap forge-section">
                <div class="forge-two">
                    <div>
                        <h2 class="forge-h3">"What it does"</h2>
                        <dl class="forge-list">
                            <div>
                                <dt>"Typed links"</dt>
                                <dd>
                                    "Every page gets a Route variant, checked by the compiler. "
                                    <a class="forge-link" href={format!("{}#typed-links", Route::DocsRouting)}>"How routes are typed"</a>
                                    <code class="forge-error">"error[E0559]: variant `Route::RoomsId` has no field named `idd`"</code>
                                </dd>
                            </div>
                            <div>
                                <dt>"Server actions"</dt>
                                <dd>
                                    "Forms post to " <a class="forge-link" href={Route::DocsActions}>"#[action] functions"</a>
                                    ". A signed CSRF token is checked on every one."
                                </dd>
                            </div>
                            <div>
                                <dt>"Streaming"</dt>
                                <dd>
                                    "Wrap a slow part in " <a class="forge-link" href={Route::DocsStreaming}>"<Await>"</a>
                                    " and the rest of the page goes out first. In "
                                    <a class="forge-link" href={Route::BlogStreamingMeasured}>"our test"</a>
                                    " first paint went from 2.23 s to 0.10 s."
                                </dd>
                            </div>
                            <div>
                                <dt>"Islands and npm components"</dt>
                                <dd>
                                    "Interactive parts in Rust " <a class="forge-link" href={Route::DocsIslands}>"compiled to WebAssembly"</a>
                                    ", or a React or Preact widget with "
                                    <a class="forge-link" href={Route::DocsNpm}>"<JsIsland>"</a> ". Only where you put them."
                                </dd>
                            </div>
                            <div>
                                <dt>"Post-quantum HTTPS"</dt>
                                <dd>
                                    "One feature flag serves "
                                    <a class="forge-link" href={Route::DocsEncryption}>"X25519MLKEM768"</a>
                                    ", the hybrid key exchange current browsers choose."
                                </dd>
                            </div>
                        </dl>
                    </div>
                    <div>
                        <h2 class="forge-h3">"What it does not do"</h2>
                        <dl class="forge-list">
                            {DOES_NOT.iter().map(|(what, state)| view! {
                                <div><dt>{*what}</dt><dd>{*state}</dd></div>
                            }).collect::<Vec<_>>()}
                        </dl>
                    </div>
                </div>
            </section>

            <section class="forge-wrap forge-section">
                <div class="forge-proof">
                    <div>
                        <h2>"This page is a Coldforge app"</h2>
                        <p>
                        {format!(
                            "It is under {HOME_KB} KB of HTML, before compression. The one script \
                             tag is structured data for search engines, and nothing runs. Run the \
                             commands to check."
                        )}
                        </p>
                        <p><a class="forge-link" href={SITE_SOURCE}>"Source of this site"</a></p>
                    </div>
                    {terminal("forge-term", &CHECKS)}
                </div>
            </section>

            <section class="forge-wrap forge-section">
                <h2 class="forge-h3">"Where to go from here"</h2>
                {link_row("From Next.js", "What carries over, and what you give up", Route::CompareNextjs)}
                {link_row("Using Axum", "What Coldforge adds on top, and when plain Axum is enough", Route::CompareAxum)}
                {link_row("Want reactivity", "Coldforge or Leptos: plain HTML, or an app in the browser", Route::CompareLeptos)}
                {link_row("Still choosing", "Axum, Actix Web, Leptos, Dioxus, Loco and more, by the job they fit", Route::Compare)}
                {link_row("Ready to try", "Install the CLI and build your first page", Route::Docs)}
            </section>

            <section class="forge-wrap forge-section">
                <div class="forge-heading-row">
                    <h2 class="forge-h3">"Recent posts"</h2>
                    <a class="forge-link" href="/blog/feed.xml">"RSS feed"</a>
                </div>
                {posts.collect::<Vec<_>>()}
            </section>

            <section class="forge-wrap forge-section">
                <div class="forge-end">
                    <p>"Built by one developer, in the open. Issues are the fastest way to change what comes next."</p>
                    <div class="forge-actions">
                        <a class="forge-button" href={GITHUB}>"Star on GitHub"</a>
                        <a class="forge-link" href={format!("{GITHUB}/issues")}>"Open an issue"</a>
                        <a class="forge-link" href={Route::Roadmap}>"Roadmap"</a>
                    </div>
                </div>
            </section>
        </main>
    }
}
