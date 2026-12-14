//! The 0.0.7 release post.

use coldforge::prelude::*;

use crate::_components::ui::*;
use crate::highlight::Lang;
use crate::{GITHUB, Route};

const LOADING: &str = r#"#[page]
fn loading() -> View {
    view! { <p class="loading">"Adding up the month..."</p> }
}"#;

const REPORT: &str = r#"#[page]
async fn page(State(state): State<AppState>) -> View {
    let nights = state.nights_per_room().await;
    view! { <table>{nights}</table> }
}"#;

const STATIC: &str = r#"#[page(static)]
fn page() -> View {
    view! { <h1>"About"</h1> }
}

// Kept until an action calls revalidate_tag("docs").
#[page(static(tags = ["docs"]))]
async fn page(State(state): State<AppState>) -> View {
    view! { <article>{state.handbook().await}</article> }
}"#;

const UPGRADE: &str = r#"cargo install coldforge-cli --version 0.0.7 --locked
cargo add coldforge@0.0.7"#;

#[page]
fn page() -> View {
    let post = crate::blog::post(&Route::BlogColdforge007);
    let (published, date) = post.map_or(("", ""), |post| (post.published, post.date));
    view! {
        <main class="blog">
            <article class="prose post">
                <p class="crumbs"><a href={Route::Blog}>"Blog"</a> <span>"/"</span> "Release"</p>
                <h1>"Coldforge 0.0.7: loading.rs and static pages"</h1>
                <p class="post-meta"><time datetime={published}>{date}</time></p>
                <p class="lede">
                    "A slow page can show a loading view inside its layouts while it renders: put a "
                    <code>"loading.rs"</code> " next to it. And a page that rarely changes can be "
                    "rendered once, when the server starts, and served from memory: "
                    <code>"#[page(static)]"</code> "."
                </p>
                <ul class="facts">
                    <li><strong class="accent">"loading.rs"</strong><span>"the layouts and a loading view first, the page after"</span></li>
                    <li><strong>"static"</strong><span>"rendered at start, kept until a tag drops it"</span></li>
                    <li><strong>"1 response"</strong><span>"the page follows the loading view in the same request"</span></li>
                    <li><strong>"0"</strong><span>"new crates in the dependency tree"</span></li>
                </ul>

                <h2 id="loading">"A loading view while the page renders"</h2>
                <p>
                    "0.0.6 streamed slow parts of a page with " <a href={format!("{}#await", Route::DocsStreaming)}><code>"<Await>"</code></a>
                    ". When the whole page is slow, add a " <code>"loading.rs"</code> " to its "
                    "folder. The layouts above it are sent at once with the loading view where the "
                    "page goes, and the page follows in the same response."
                </p>
                <Code file="app/report/loading.rs" code={LOADING} />
                <Code file="app/report/page.rs" code={REPORT} />
                <figure class="figure">
                    <div class="figure-visual term-visual">
                        <div class="term">
                            <div class="term-bar"><i></i><i></i><i></i><span>"One response, two chunks"</span></div>
                            <pre class="wrap"><span class="t-dim">"first, at once\n"</span>"<title>Monthly report</title> ... <nav>...</nav><main>\n<template id=\"cf-a0\"></template><p class=\"loading\">Adding up the month...</p><!--/cf-a0-->\n"<span class="t-dim">"\nthen, when the page is done\n"</span><span class="t-hl">"<template id=\"cf-r0\"><table>...</table></template>\n<script nonce=\"...\">__cf_swap(0)</script>"</span>"\n</body></html>"</pre>
                        </div>
                    </div>
                    <figcaption>"What the browser receives for /report in the hello example, a page that takes 500 ms. The title in the first chunk is the page's own."</figcaption>
                </figure>
                <ul>
                    <li>"A page that is ready as soon as its layouts are is sent whole, without the loading view. A loading view only shows when it helps."</li>
                    <li>"The head is complete from the start: every " <code>"metadata()"</code> ", the page's too, is waited for before the first byte."</li>
                    <li>"A failure before the first byte keeps its status and error page, as on any page. After it, the nearest " <code>"error.rs"</code> " or " <code>"not_found.rs"</code> " is shown where the page goes, marked " <code>"noindex"</code> ", and a redirect is followed in the browser."</li>
                    <li>"A " <code>"loading.rs"</code> " covers its folder and every folder below it. " <code>"coldforge routes"</code> " lists each one with the URLs it covers."</li>
                </ul>

                <h2 id="static">"Static pages, rendered when the server starts"</h2>
                <p>
                    <code>"#[page(static)]"</code> " keeps a page in memory until a tag drops it. "
                    "A static page without parameters is rendered by " <code>"serve()"</code>
                    " once the port is open, before the first request, so even its first visitor "
                    "gets the copy."
                </p>
                <Code file="app/about/page.rs" code={STATIC} />
                <ul>
                    <li>"It is never stale. " <a href={format!("{}#revalidate", Route::DocsStreaming)}><code>"revalidate_tag"</code></a> " drops it, and the next visit renders it again."</li>
                    <li>"A static page with parameters, such as " <code>"app/rooms/[id]/page.rs"</code> ", is rendered on each URL's first visit, then kept."</li>
                    <li>"Forms still work: each visitor gets their own CSRF token and a fresh CSP nonce, as on any cached page."</li>
                    <li>"In the hello example, " <code>"/about"</code> " answers " <code>"x-coldforge-cache: hit"</code> " on the server's very first request."</li>
                </ul>

                <h2 id="cache">"Cached pages that stream are kept too"</h2>
                <p>
                    "A cached or static page with " <code>"<Await>"</code> " parts or a "
                    <code>"loading.rs"</code> " is now rendered whole for the cache. In 0.0.6 "
                    "such a page streamed on every request and was never kept. Now the visitor "
                    "on a miss waits for its parts, and every visitor after that gets the whole "
                    "page from memory."
                </p>

                <h2 id="upgrade">"Upgrade to 0.0.7"</h2>
                <Code lang={Lang::Shell} file="Terminal" code={UPGRADE} />
                <p>
                    "No changes are needed. A page with " <code>"cache(...)"</code> " and "
                    <code>"<Await>"</code> " parts now waits for them on a miss instead of "
                    "streaming. Leave " <code>"cache(...)"</code> " off a page that should always stream."
                </p>
                <p>"Coldforge is pre-alpha: expect breaking changes before 0.1."</p>

                <h2 id="read-more">"Read more"</h2>
                <ul>
                    <li><a href={format!("{}#loading", Route::DocsStreaming)}>"loading.rs in the docs"</a></li>
                    <li><a href={format!("{}#static", Route::DocsStreaming)}>"Static pages in the docs"</a></li>
                    <li><a href={format!("{GITHUB}/pull/82")}>"The pull request: loading.rs and #[page(static)] (#82)"</a></li>
                    <li><a href={Route::BlogColdforge006}>"The 0.0.6 release: streaming, caching and 26 fixes"</a></li>
                    <li><a href={Route::Roadmap}>"What comes next, on the roadmap"</a></li>
                </ul>
            </article>
        </main>
    }
}
