use coldforge::prelude::*;

use crate::Route;
use crate::_components::ui::*;

const TOC: &[(&str, &str)] = &[
    ("await", "Stream slow parts"),
    ("how-streaming", "How a page streams"),
    ("page-cache", "Cache a page"),
    ("data-cache", "Cache data"),
    ("revalidate", "Revalidate by tag"),
    ("what-is-kept", "What is kept"),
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

#[page]
fn page() -> View {
    view! {
        <DocPage section="Building your app" title="Streaming and caching" toc={TOC}
            prev={Some((Route::DocsSessions, "Sessions"))}
            next={Some((Route::DocsTesting, "Testing"))}>
            <p class="lede">
                "A page does not have to wait for its slowest part. " <code>"<Await>"</code>
                " sends the page at once and streams slow parts in as they finish. Pages and "
                "data that do not change on every request can be kept in memory, and dropped "
                "by tag when they do change."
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
                <li>"Each part is sent when its future finishes, in any order, in the same response. A part inside a part streams too. A small script, carrying the page's CSP nonce, puts each one in place."</li>
                <li>"A future that is already done when the page is sent, for example because its data was " <a href="#data-cache">"cached"</a> ", is written in place with no fallback."</li>
                <li>"A part handles its own errors: it can no longer change the status. A part that panics renders nothing and is logged."</li>
                <li>"A streamed page is sent " <code>"private, no-store"</code> ", without compression, and with " <code>"X-Accel-Buffering: no"</code> " so nginx passes it through. In production the request deadline covers the whole body; parts still running then keep their fallbacks."</li>
                <li>"Islands inside a part hydrate. An " <a href={format!("{}#fetch", Route::DocsActions)}>"<ActionForm> sent without a page load"</a> " puts the parts of the page it gets back in place too."</li>
                <li>"Streaming needs JavaScript: without it, readers see the fallbacks. There is no " <code>"loading.rs"</code> " yet."</li>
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
                <li>"Never kept: answers other than " <code>"200"</code> ", answers that set a cookie or are " <code>"private"</code> ", " <code>"no-store"</code> " or " <code>"no-cache"</code> " (so streamed pages are not), bodies over 2 MiB, and pages that showed a visitor's own " <a href={Route::DocsSessions}>"session"</a> "."</li>
                <li>"A page that looked at the session of a visitor without one, such as a layout checking for a flash message, is kept for visitors without a session only, and sent with " <code>"Vary: Cookie"</code> "."</li>
                <li>"Forms work on cached pages: each visitor gets their own CSRF token and page field, and the CSP nonce is new on every response."</li>
                <li>"The cache is in the process: at most 10,000 entries and 64 MiB of pages. Each instance of the app has its own, and a restart empties it."</li>
            </ul>
        </DocPage>
    }
}
