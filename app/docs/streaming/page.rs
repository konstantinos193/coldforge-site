use coldforge::prelude::*;

use crate::Route;
use crate::_components::ui::*;
use crate::highlight::Lang;

const TOC: &[(&str, &str)] = &[
    ("await", "Stream slow parts"),
    ("how-streaming", "How a page streams"),
    ("loading", "Show a loading view"),
    ("page-cache", "Cache a page"),
    ("static", "Static pages"),
    ("data-cache", "Cache data"),
    ("revalidate", "Revalidate by tag"),
    ("what-is-kept", "What is kept"),
    ("export", "A folder of HTML"),
    ("instances", "Several instances"),
];

const AWAIT: &str = r#"#[page]
async fn page(Path(id): Path<u32>, State(state): State<AppState>) -> Result<View> {
    let room = state.room(id).ok_or_else(Error::not_found)?;
    Ok(view! {
        <h1>{&room.name}</h1>
        <Await future={availability(state.clone(), id)}>
            <p>"Checking availability..."</p>
        </Await>
    })
}

/// Slow: the page does not wait for it.
async fn availability(state: AppState, id: u32) -> View {
    let free = state.free_nights(id).await;
    view! { <p>{free} " of 30 nights free."</p> }
}"#;

const LOADING: &str = r#"use coldforge::prelude::*;

#[page]
fn loading() -> View {
    view! { <p class="loading">"Adding up the month..."</p> }
}"#;

const STATIC: &str = r#"#[page(static)]
fn page() -> View {
    view! {
        <h1>"About"</h1>
        <p>"Rendered once, when the server starts."</p>
    }
}

// Kept until an action calls revalidate_tag("docs").
#[page(static(tags = ["docs"]))]
async fn page(State(state): State<AppState>) -> View {
    view! { <article>{state.handbook().await}</article> }
}"#;

const STATIC_PARAMS: &str = r#"#[page(static(tags = ["guides"], params = guides))]
async fn page(Path(slug): Path<String>) -> View {
    view! { <h1>{slug}</h1> }
}

async fn guides() -> Vec<crate::Route> {
    ["install", "deploy"]
        .map(|slug| crate::Route::GuidesSlug { slug: slug.to_owned() })
        .into()
}"#;

const EXPORT: &str = "coldforge build --prerender dist
coldforge: built /home/me/my-app/target/release/my-app
coldforge: exported 3 pages and 9 files to /home/me/my-app/dist";

const REDIS: &str = r#"# Cargo.toml
coldforge = { version = "0.1.1", features = ["redis"] }

# every instance
COLDFORGE_REDIS_URL=redis://cache.internal:6379"#;

const SHARED: &str = r#"use coldforge::cache::shared_cached; // not in the prelude
use std::time::Duration;

let report = shared_cached("report", &["bookings"], Duration::from_secs(300), || async {
    db.monthly_report().await // a slow query, now run once for every instance
})
.await;"#;

const PAGE_CACHE: &str = r#"#[page(cache(revalidate = "60s", tags = ["rooms"]))]
async fn page(State(state): State<AppState>) -> View {
    view! {
        <ul>
            {state.rooms.iter().map(|room| view! { <li>{&room.name}</li> }).collect::<Vec<_>>()}
        </ul>
    }
}"#;

const DATA_CACHE: &str = r#"use std::time::Duration;

async fn availability(state: AppState, id: u32) -> View {
    let free = cached(&format!("availability:{id}"), &["rooms"], Duration::from_secs(60), || async {
        state.free_nights(id).await
    })
    .await;
    view! { <p>{free} " of 30 nights free."</p> }
}"#;

const REVALIDATE: &str = r#"#[action]
async fn book(State(state): State<AppState>, Form(form): Form<Booking>) -> Result<Redirect> {
    state.book(&form).await?;
    // The rooms list and every room's availability changed.
    revalidate_tag("rooms");
    Ok(Redirect::back())
}"#;

#[page(static)]
fn page() -> View {
    view! {
        <DocPage section="Building your app" title="Streaming and caching" toc={TOC}
            prev={Some((Route::DocsJobs, "Jobs and email"))}
            next={Some((Route::DocsLive, "Live pages"))}>
            <p class="lede">
                "A page does not have to wait for its slowest part. " <code>"<Await>"</code>
                " sends the page at once and streams slow parts in as they finish, and a "
                <code>"loading.rs"</code> " shows while a slow page renders. Pages and data that "
                "do not change on every request can be kept in memory, and dropped by tag when "
                "they do change."
            </p>

            <h2 id="await">"Stream slow parts"</h2>
            <p>
                "Give " <code>"<Await>"</code> " a future that returns a view, and put the "
                "fallback inside it. The page is sent with the fallback in its place; the "
                "future's view replaces it when it is ready."
            </p>
            <Code file="app/rooms/[id]/page.rs" code={AWAIT} />
            <p>
                "The future must own what it uses: pass clones, not references. A missing "
                <code>"future"</code> " or a value that is not a future is a compile error."
            </p>

            <h2 id="how-streaming">"How a page streams"</h2>
            <ul>
                <li>"Layouts, the page and " <code>"metadata()"</code> " finish before the first byte, so the status, headers, redirects, " <a href={format!("{}#errors", Route::DocsRouting)}>"error pages"</a> " and the head work as on any page. Only " <code>"<Await>"</code> " parts are sent later."</li>
                <li>"By default each part is sent when its future finishes, in any order, in the same response. A part inside a part streams too. A small script, carrying the page's CSP nonce, puts each one in place."</li>
                <li>"A future that is already done when the page is sent, for example because its data was " <a href="#data-cache">"cached"</a> ", is written in place with no fallback."</li>
                <li>"A part handles its own errors: it can no longer change the status. A part that panics renders nothing and is logged."</li>
                <li>"A streamed page is sent " <code>"private, no-store"</code> ", without compression, and with " <code>"X-Accel-Buffering: no"</code> " so nginx passes it through. In production the request deadline covers the whole body; parts still running then keep their fallbacks."</li>
                <li>"Islands inside a part hydrate. An " <a href={format!("{}#fetch", Route::DocsActions)}>"<ActionForm> sent without a page load"</a> " puts the parts of the page it gets back in place too."</li>
                <li>"That default needs JavaScript: without it, readers see the fallbacks."</li>
            </ul>
            <p>
                "For readers without JavaScript, set " <code>"streaming = \"in-order\""</code>
                " under " <code>"[server]"</code> " in " <a href={Route::DocsConfiguration}>"coldforge.toml"</a>
                ", or " <code>"COLDFORGE_STREAMING=in-order"</code> ". Every part still starts at "
                "once, but the page is written in document order, each part in place once it "
                "finishes, with no placeholder and no script. The page then takes as long as its "
                "slowest part."
            </p>

            <h2 id="loading">"Show a loading view"</h2>
            <p>
                "A " <code>"loading.rs"</code> " in a folder is shown where the folder's page goes "
                "while that page is still rendering. It holds a " <code>"#[page]"</code> " function, "
                "and covers every page in the folder and below it."
            </p>
            <Code file="app/report/loading.rs" code={LOADING} />
            <ul>
                <li>"The page, and any layouts below the " <code>"loading.rs"</code> " folder, render alongside the layouts above it, every " <code>"metadata()"</code> " and the loading view. A page that is done by then is sent whole, without the loading view."</li>
                <li>"Otherwise the layouts are sent at once with the loading view in the page's place, and the page follows in the same response, as an " <a href="#await">"<Await>"</a> " part. The head is complete in the first chunk: the page's own title is in it."</li>
                <li>"A failure before the first byte keeps its status and " <a href={format!("{}#errors", Route::DocsRouting)}>"error page"</a> ". After it, the nearest " <code>"error.rs"</code> " or " <code>"not_found.rs"</code> " is shown in the page's place and marked " <code>"noindex"</code> ", and a redirect is followed in the browser."</li>
                <li><code>"coldforge routes"</code> " lists each " <code>"loading.rs"</code> " with the URLs it covers."</li>
            </ul>

            <h2 id="page-cache">"Cache a page"</h2>
            <p>
                <code>"cache(...)"</code> " on " <code>"#[page]"</code> " keeps the rendered page "
                "in memory. It renders once, then is served from memory. After "
                <code>"revalidate"</code> ", the old copy is still served while one new render "
                "runs in the background, as a visitor without cookies."
            </p>
            <Code file="app/rooms/page.rs" code={PAGE_CACHE} />
            <ul>
                <li>"The key is the path and the query string. " <code>"HEAD"</code> " is answered from the " <code>"GET"</code> "'s copy, and requests with " <code>"Authorization"</code> " skip the cache."</li>
                <li>"Visitors who arrive while a page renders for the first time wait for that one render."</li>
                <li>"The " <code>"x-coldforge-cache"</code> " header says " <code>"hit"</code> ", " <code>"miss"</code> " or " <code>"stale"</code> "."</li>
            </ul>

            <h2 id="static">"Static pages"</h2>
            <p>
                <code>"#[page(static)]"</code> " keeps a page in memory until a tag drops it. It is "
                "never stale; if the cache fills up, it renders again on its next visit. Give it " <code>"tags"</code> " to drop it from an action with "
                <a href="#revalidate"><code>"revalidate_tag"</code></a> "."
            </p>
            <Code file="app/about/page.rs" code={STATIC} />
            <ul>
                <li>"Static pages without parameters are rendered by " <code>"serve()"</code> " once the port is open, before the first request: even the first visitor gets the copy. A page that fails then is logged, and renders on its first visit."</li>
                <li>"A static page with parameters, such as " <code>"app/rooms/[id]/page.rs"</code> ", is rendered on each URL's first visit, then kept. Give it " <code>"params"</code> ", an async function listing URLs (any list of " <code>"Route"</code> "s or strings), and those render at start too. The function may take " <code>"State"</code> " and return a " <code>"Result"</code> "; if it fails, the server logs why and renders those pages on their first visit, and an export stops."</li>
                <li>"The rules in " <a href="#what-is-kept">"What is kept"</a> " apply: a page that is not a " <code>"200"</code> " or that showed a visitor's session is not kept."</li>
            </ul>
            <Code file="app/guides/[slug]/page.rs" code={STATIC_PARAMS} />

            <h2 id="data-cache">"Cache data"</h2>
            <p>
                <code>"cached(key, tags, ttl, load)"</code> " keeps a value for " <code>"ttl"</code>
                ". When several requests miss the same key at once, one runs " <code>"load"</code>
                " and the others wait for its value. " <code>"try_cached"</code> " takes a load "
                "that returns a " <code>"Result"</code> " and keeps only " <code>"Ok"</code> " values."
            </p>
            <Code code={DATA_CACHE} />
            <p>
                "A key kept with another type reads as a miss. Both are in the prelude, with "
                <code>"revalidate_tag"</code> "."
            </p>

            <h2 id="revalidate">"Revalidate by tag"</h2>
            <p>
                <code>"revalidate_tag"</code> " drops every page and value with that tag, so the "
                "next request renders or loads again. Call it in the action that changed the data. "
                "A load that is running when it is called is not kept."
            </p>
            <Code code={REVALIDATE} />

            <h2 id="what-is-kept">"What is kept"</h2>
            <ul>
                <li>"Never kept: answers other than " <code>"200"</code> ", answers that set a cookie or are " <code>"private"</code> ", " <code>"no-store"</code> " or " <code>"no-cache"</code> ", bodies over 2 MiB, and pages that showed a visitor's own " <a href={Route::DocsSessions}>"session"</a> "."</li>
                <li>"A page that looked at the session of a visitor without one, such as a layout checking for a flash message, is kept for visitors without a session only, and sent with " <code>"Vary: Cookie"</code> "."</li>
                <li>"A page with " <code>"<Await>"</code> " parts or a " <code>"loading.rs"</code> " is rendered whole for the cache: the visitor on a miss waits for its parts, and every later one gets the copy at once."</li>
                <li>"Forms work on cached pages: each visitor gets their own CSRF token and page field, and the CSP nonce is new on every response."</li>
                <li>"The cache is in the process: at most 10,000 entries and 64 MiB of pages. Each instance of the app has its own, and a restart empties it, unless " <a href="#instances">"Redis"</a> " is set."</li>
            </ul>

            <h2 id="export">"A folder of HTML"</h2>
            <p>
                <code>"coldforge build --prerender <dir>"</code> " writes every static page as "
                <code>"index.html"</code> " in its folder, with every embedded file (styles, "
                "public/, islands, npm chunks) at its URL: a folder any CDN or static host "
                "serves. A page with a form is left out, since its token and action need the "
                "server. Tests can call " <code>"coldforge::cache::export_static"</code> "."
            </p>
            <Code lang={Lang::Plain} file="Terminal" code={EXPORT} />
            <p>
                "Exporting into the same folder again removes the pages and files that are gone from "
                "the app. The export lists what it wrote in " <code>".coldforge-export.json"</code>
                ", so files you added yourself stay. Two outputs for one path stop it before it "
                "writes anything."
            </p>

            <p>
                "To update pages that are already open, use a " <a href={Route::DocsLive}>"live block"</a> "."
            </p>

            <h2 id="instances">"Several instances"</h2>
            <p>
                "Each instance has its own cache. With the " <code>"redis"</code> " feature and "
                <code>"COLDFORGE_REDIS_URL"</code> ", they share it: a page one instance renders "
                "is served by all for up to 7 days, and " <code>"revalidate_tag"</code> " reaches "
                "every one. Each "
                "keeps its in-memory copies in front of Redis; a revalidation bumps the tag's "
                "version in Redis and is published to the others, and a copy stored under an "
                "older version is never served. Pages are shared within one build only, so a new "
                "release never serves HTML that points at the last one's stylesheet."
            </p>
            <Code lang={Lang::Shell} code={REDIS} />
            <p>
                <code>"cached"</code> " values stay in each instance, since they need not "
                "serialize. For values worth computing once for all, "
                <code>"shared_cached"</code> " keeps them in Redis as JSON; without Redis it is "
                <code>"cached"</code> ". Sessions go to Redis with " <code>"RedisStore"</code>
                " (see " <a href={Route::DocsSessions}>"Sessions"</a> ")."
            </p>
            <Code code={SHARED} />
        </DocPage>
    }
}
