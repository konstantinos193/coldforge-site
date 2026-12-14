//! Streaming HTML in Rust, measured: one blog page with a slow comments API, blocking, streamed
//! and cached. Every number comes from a release build of the demo app, read in Chromium.

use coldforge::prelude::*;

use crate::_components::ui::*;
use crate::highlight::Lang;
use crate::{GITHUB, Route};

/// The short that shows the same three runs.
const SHORT: &str = "https://youtube.com/shorts/Pf2tAQydBv0";

/// The three runs: what was measured, the page's first paint, and what the reader saw.
const RUNS: [(&str, &str, &str); 3] = [
    ("Blocking: the page awaits the comments", "2.23 s", "A blank tab, then everything at once"),
    ("Streaming: the comments in <Await>", "0.10 s", "The article; the comments at 2.05 s"),
    ("Second visit: the comments cached", "0.08 s", "The whole page, comments included"),
];

const BLOCKING: &str = r#"#[page]
async fn page() -> View {
    let comments = comments::fetch().await; // the slow API: 2 s
    view! {
        {article::body()}
        {comments::list(comments)}
    }
}"#;

const STREAMING: &str = r#"#[page]
fn page() -> View {
    view! {
        {article::body()}
        <Await future={comments::section()}>
            <p class="loading">"Loading comments..."</p>
        </Await>
    }
}"#;

const CACHED: &str = r#"pub async fn cached_fetch() -> Vec<Comment> {
    cached("comments", &["comments"], Duration::from_secs(60), fetch).await
}

pub async fn section() -> View {
    list(cached_fetch().await)
}"#;

const NEW: &str = r#"cargo install coldforge-cli --locked
coldforge new blog
cd blog && coldforge dev"#;

#[page]
fn page() -> View {
    let post = crate::blog::post(&Route::BlogStreamingMeasured);
    let (published, date) = post.map_or(("", ""), |post| (post.published, post.date));
    view! {
        <main class="blog">
            <article class="prose post">
                <p class="crumbs"><a href={Route::Blog}>"Blog"</a> <span>"/"</span> "Measured"</p>
                <h1>"Streaming HTML in Rust, measured"</h1>
                <p class="post-meta"><time datetime={published}>{date}</time></p>
                <p class="lede">
                    "A blog post whose comments come from a slow API. Rendered the usual way, the "
                    "reader stares at a blank tab for 2.23 seconds. With the comments streamed, "
                    "the article is on screen in 0.10 seconds. Here is the code for both, and "
                    "what went over the wire."
                </p>
                <ul class="facts">
                    <li><strong>"2.23 s"</strong><span>"to first paint when the page waits for its comments"</span></li>
                    <li><strong class="accent">"0.10 s"</strong><span>"to first paint with the comments in <Await>"</span></li>
                    <li><strong>"0.08 s"</strong><span>"for the next reader, with the comments cached"</span></li>
                    <li><strong>"1"</strong><span>"response, sent in two chunks"</span></li>
                </ul>

                <h2 id="blocking">"The page that waits"</h2>
                <p>
                    "The demo is a one-page blog: a short article, then its comments. The comments "
                    "come from an API that takes 2 seconds to answer, simulated with a sleep. The "
                    "obvious page loads them, then renders:"
                </p>
                <Code file="app/blocking/page.rs" code={BLOCKING} />
                <p>
                    "Nothing is sent until the comments are back. Chromium painted this page "
                    "after 2,228 ms. The article, which was ready at once, waited with them."
                </p>

                <h2 id="streaming">"Wrap the slow part"</h2>
                <p>
                    "Move the comments into " <code>"<Await>"</code> " with a fallback inside, and "
                    "the page is sent without them. The comments follow in the same response "
                    "when the future finishes:"
                </p>
                <Code file="app/page.rs" code={STREAMING} />
                <p>
                    "Chromium painted the article after 100 ms, with " <em>"Loading comments..."</em>
                    " in place of the comments. The comments replaced it at 2.05 s, when the API "
                    "answered. The reader was reading for those two seconds instead of waiting."
                </p>

                <h2 id="wire">"What went over the wire"</h2>
                <p>"Read chunk by chunk with a small Node script, the response to " <code>"/"</code> " came in two pieces:"</p>
                <figure class="figure">
                    <div class="figure-visual term-visual">
                        <div class="term">
                            <div class="term-bar"><i></i><i></i><i></i><span>"GET / in two chunks"</span></div>
                            <pre class="wrap"><span class="t-dim">"45 ms, 1010 bytes\n"</span>"<h1>Shipping a website as one file</h1> ...\n<h2>Comments</h2>\n<template id=\"cf-a0\"></template><p class=\"loading\">Loading comments...</p><!--/cf-a0-->\n"<span class="t-dim">"\n2052 ms, 289 bytes\n"</span><span class="t-hl">"<template id=\"cf-r0\"><ul class=\"comments\"><li><b>@mara</b>...</li></ul></template>\n<script nonce=\"...\">__cf_swap(0)</script>"</span>"\n</body></html>"</pre>
                        </div>
                    </div>
                    <figcaption>"The first chunk is the whole article and the fallback. The second holds the comments and a one-line call that swaps them in."</figcaption>
                </figure>
                <p>
                    "It is still one HTML response. No second request, no JSON endpoint for the "
                    "comments, and no framework script in the browser: the swap is a small inline "
                    "function sent with the first chunk."
                </p>

                <h2 id="cached">"The next reader does not wait"</h2>
                <p>"Cache the comments for 60 seconds, under a tag a new comment can clear:"</p>
                <Code file="src/comments.rs" code={CACHED} />
                <p>
                    "On the second visit the comments were already in memory, so "
                    <code>"<Await>"</code> " wrote them in place with no fallback. Chromium painted "
                    "the whole page, comments included, after 76 ms. Calling "
                    <code>"revalidate_tag(\"comments\")"</code> " after a new comment makes the next "
                    "reader load them again."
                </p>

                <h2 id="results">"The three runs"</h2>
                <div class="table">
                    <table>
                        <thead><tr><th>"Run"</th><th>"First paint"</th><th>"What the reader saw"</th></tr></thead>
                        <tbody>
                            {RUNS.iter().map(|(run, paint, saw)| view! {
                                <tr><td>{*run}</td><td><strong>{*paint}</strong></td><td>{*saw}</td></tr>
                            }).collect::<Vec<_>>()}
                        </tbody>
                    </table>
                </div>
                <Note>
                    <p>
                        <strong>"How this was measured."</strong> " On 14 December 2026, a release "
                        "build of the demo on Coldforge 0.0.6, run on a Windows laptop and read "
                        "over localhost. First paint is Chromium's first-contentful-paint, read "
                        "with Playwright at a 390 px wide window. The comments API is a 2 second "
                        "sleep. Over a real network every number grows by the round trip; the "
                        "difference between them does not."
                    </p>
                </Note>

                <h2 id="when">"When to stream"</h2>
                <ul>
                    <li>"Stream a part that is slow and not what the reader came for: comments, recommendations, a price from another service."</li>
                    <li>"Do not stream the main content. If the reader came for the comments, the fallback is just a slower blank page."</li>
                    <li>"Status codes, redirects and the head are decided before the first byte, so a missing post still answers 404."</li>
                    <li>"Readers without JavaScript keep the fallback for now. The streamed part needs the inline swap script."</li>
                </ul>

                <h2 id="try">"Try it"</h2>
                <Code lang={Lang::Shell} file="Terminal" code={NEW} />
                <p>
                    "Then wrap something slow in " <code>"<Await>"</code> ". The details are in "
                    <a href={Route::DocsStreaming}>"the streaming and caching docs"</a> ". The same "
                    "three runs are also " <a href={SHORT}>"a 30 second video"</a> "."
                </p>

                <h2 id="read-more">"Read more"</h2>
                <ul>
                    <li><a href={Route::DocsStreaming}>"Streaming and caching: <Await>, cached() and revalidate_tag"</a></li>
                    <li><a href={Route::BlogColdforge006}>"The 0.0.6 release, which added streaming"</a></li>
                    <li><a href={Route::CompareNextjs}>"How this compares with Suspense in Next.js"</a></li>
                    <li><a href={GITHUB}>"Coldforge on GitHub"</a></li>
                </ul>
            </article>
        </main>
    }
}
