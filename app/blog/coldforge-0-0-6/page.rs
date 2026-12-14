//! The 0.0.6 release post.

use coldforge::prelude::*;

use crate::_components::ui::*;
use crate::highlight::Lang;
use crate::{GITHUB, Route};

/// The issues fixed in this release, by area: the area, then each issue's number and what
/// changed.
const FIXES: [(&str, &[(u32, &str)]); 5] = [
    (
        "The coldforge command",
        &[
            (49, "coldforge new refuses Rust keywords such as gen and async as project names, before it writes anything."),
            (50, "coldforge new refuses --git and --coldforge-path together, in either order."),
            (51, "Every command answers --help and -h without opening a project or starting a build."),
            (65, "dev, build and start take --bin <name>, and use Cargo's default-run when it is set. With neither and several binaries, the error lists them."),
            (52, "coldforge dev notices a public/, styles/ or migrations/ folder created while it runs, and watches it from then on."),
            (53, "The SQLite starter's build script tracks migrations/, and coldforge dev watches it, so a new migration is embedded without a Rust edit."),
            (68, "A port change in coldforge.toml during coldforge dev moves the app and its readiness check. A bad or taken address keeps the app running."),
        ],
    ),
    (
        "Builds",
        &[
            (75, "A fresh project no longer reruns the build script on every cargo check because public/ or styles/ is missing."),
            (70, "Creating or removing coldforge.toml reruns the build script, so a Tailwind CLI chosen there is used."),
            (71, "A handler in route.rs under #[cfg(...)] is mounted under the same condition, and coldforge routes shows it."),
            (62, "app/self/page.rs builds, as Route::SelfPage. Self is a Rust keyword."),
            (64, "Settings you put in [profile.cfislands] now win over the defaults Coldforge sets for the islands build."),
            (74, "A JavaScript module whose comments or strings mention import \"./x.js\" builds. Real relative imports are still refused."),
        ],
    ),
    (
        "Islands",
        &[
            (55, "<textarea>{value}</textarea> shows its text without hydration markers, and follows a signal."),
            (56, "An optional value, checked or selected that becomes None clears what the field shows, not only the attribute."),
            (57, "Rows written straight inside a <table> hydrate. The server writes the <tbody> the browser would add."),
            (54, "A click on an SVG icon in a button, before an interaction island has loaded, reaches the button once."),
            (67, "When the WebAssembly fails to load, the next interaction tries again instead of the page needing a reload."),
            (66, "A second <ActionForm> on the page can be sent while the first is still sending. A double click still posts once."),
            (60, "After an <ActionForm> redirects, the new page's stylesheets, description, canonical URL and Open Graph tags replace the old page's."),
            (72, "i128 and u128 props past the 64-bit range hydrate."),
            (73, "Maps with bool, i128 or u128 keys hydrate."),
        ],
    ),
    (
        "Styles",
        &[
            (58, "A Tailwind directive inside a CSS comment no longer makes a plain stylesheet need Tailwind."),
            (59, "Relative url(...) in styles/ resolves as if styles/ were the site root, so it reaches files in public/."),
            (61, "@import rules at the top of any stylesheet move to the top of the bundle, where browsers read them."),
        ],
    ),
    (
        "Server",
        &[(69, "Files in public/ answer a single byte range with 206, so audio and video can seek.")],
    ),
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

async fn availability(state: AppState, id: u32) -> View {
    let free = state.free_nights(id).await; // a slow call
    view! { <p>{free} " of 30 nights free."</p> }
}"#;

const PAGE_CACHE: &str = r#"#[page(cache(revalidate = "60s", tags = ["rooms"]))]
async fn page(State(state): State<AppState>) -> View {
    view! { <ul>{state.rooms.iter().map(|room| view! { <li>{&room.name}</li> }).collect::<Vec<_>>()}</ul> }
}"#;

const DATA_CACHE: &str = r#"let free = cached(&format!("availability:{id}"), &["rooms"], Duration::from_secs(60), || async {
    channel_manager.free_nights(id).await
})
.await;

// In the action that took a booking:
revalidate_tag("rooms");"#;

const UPGRADE: &str = r#"cargo install coldforge-cli --version 0.0.6 --locked
cargo add coldforge@0.0.6"#;

#[page]
fn page() -> View {
    let post = crate::blog::post(&Route::BlogColdforge006);
    let (published, date) = post.map_or(("", ""), |post| (post.published, post.date));
    view! {
        <main class="blog">
            <article class="prose post">
                <p class="crumbs"><a href={Route::Blog}>"Blog"</a> <span>"/"</span> "Release"</p>
                <h1>"Coldforge 0.0.6: streaming, caching and 26 fixes"</h1>
                <p class="post-meta"><time datetime={published}>{date}</time></p>
                <p class="lede">
                    "A page can now be sent before its slow parts are ready: "
                    <code>"<Await>"</code> " streams them in as they finish. Pages and data can be "
                    "kept in memory and refreshed by tag. And every open issue, 26 of them, is fixed."
                </p>
                <ul class="facts">
                    <li><strong class="accent">"<Await>"</strong><span>"slow parts stream in, in the order they finish"</span></li>
                    <li><strong>"1 line"</strong><span>"to keep a page in memory: #[page(cache(...))]"</span></li>
                    <li><strong>"26"</strong><span>"issues fixed, #49 to #75"</span></li>
                    <li><strong>"0"</strong><span>"new crates in the dependency tree"</span></li>
                </ul>

                <h2 id="streaming">"Send the page now, the slow parts when they are ready"</h2>
                <p>
                    "Wrap a slow part in " <code>"<Await future={...}>"</code> " with a fallback "
                    "inside. The page is sent at once with the fallback in its place, and the "
                    "part follows in the same response when its future finishes."
                </p>
                <Code file="app/rooms/[id]/page.rs" code={AWAIT} />
                <figure class="figure">
                    <div class="figure-visual term-visual">
                        <div class="term">
                            <div class="term-bar"><i></i><i></i><i></i><span>"One response, two chunks"</span></div>
                            <pre class="wrap"><span class="t-dim">"first, at once\n"</span>"<h1>Sea view</h1>\n<template id=\"cf-a0\"></template><p>Checking availability...</p><!--/cf-a0-->\n"<span class="t-dim">"\nthen, when the future is done\n"</span><span class="t-hl">"<template id=\"cf-r0\"><p>30 of 30 nights free.</p></template>\n<script nonce=\"...\">__cf_swap(0)</script>"</span>"\n</body></html>"</pre>
                        </div>
                    </div>
                    <figcaption>"What the browser receives for the page above. A small script puts each part where its placeholder is. In the hello example the first chunk arrives in under 300 ms and the part 400 ms later."</figcaption>
                </figure>
                <ul>
                    <li>"Layouts, the page itself and " <code>"metadata()"</code> " still finish before the first byte. Status codes, redirects, error pages and the head work as before. Only " <code>"<Await>"</code> " parts wait."</li>
                    <li>"Parts arrive in the order they finish, not the order they are written. A part inside a part streams too."</li>
                    <li>"A future that is already done when the page is sent, because its data was cached, is written in place, with no fallback."</li>
                    <li>"A streamed page is " <code>"private, no-store"</code> " and is not compressed, so nothing holds the parts back. In production the request deadline covers the whole body: parts still running then keep their fallbacks."</li>
                    <li>"A part that panics renders nothing and is logged. An island inside a part still hydrates."</li>
                    <li>"Not yet: " <code>"loading.rs"</code> ", and readers without JavaScript see the fallbacks."</li>
                </ul>

                <h2 id="caching">"Keep pages and data in memory"</h2>
                <p>
                    "One attribute keeps a page. It renders once, then is served from memory. "
                    "After " <code>"revalidate"</code> " the old copy is still served while one "
                    "new render runs in the background."
                </p>
                <Code file="app/rooms/page.rs" code={PAGE_CACHE} />
                <p>
                    <code>"cached"</code> " does the same for any value. Visitors who ask at the "
                    "same moment wait for one load. " <code>"revalidate_tag"</code> " drops every "
                    "page and value with that tag, so the next visitor sees the change."
                </p>
                <Code code={DATA_CACHE} />
                <ul>
                    <li>"Forms on a cached page still work: each visitor gets their own CSRF token and a fresh CSP nonce."</li>
                    <li>"Never kept: answers other than 200, answers that set a cookie or are private, streamed pages, bodies over 2 MiB, and pages that showed a visitor's own session."</li>
                    <li><code>"try_cached"</code> " keeps only " <code>"Ok"</code> " values. The " <code>"x-coldforge-cache"</code> " header says " <code>"hit"</code> ", " <code>"miss"</code> " or " <code>"stale"</code> "."</li>
                    <li>"The cache lives in the process: at most 10,000 entries and 64 MiB of pages. Each instance has its own, for now."</li>
                </ul>
                <p>
                    "The two work together. In the hello example, the room page streams its "
                    "availability the first time. The value is then cached, so the next visit "
                    "has it in place at once, until a booking calls " <code>"revalidate_tag(\"rooms\")"</code> "."
                </p>

                <h2 id="fixes">"Every open issue, fixed"</h2>
                <p>
                    "The issues opened on 12 December are all closed, each with tests. The "
                    "browser side is checked in Chromium in CI."
                </p>
                {FIXES.iter().map(|(area, issues)| view! {
                    <h3>{*area}</h3>
                    <ul>
                        {issues.iter().map(|(number, text)| view! {
                            <li><a href={format!("{GITHUB}/issues/{number}")}>{format!("#{number}")}</a> " " {*text}</li>
                        }).collect::<Vec<_>>()}
                    </ul>
                }).collect::<Vec<_>>()}
                <p>"CI is quicker too: pull requests test on Linux, and every merge still tests Linux, Windows and macOS."</p>

                <h2 id="upgrade">"Upgrade to 0.0.6"</h2>
                <Code lang={Lang::Shell} file="Terminal" code={UPGRADE} />
                <p>"Most apps need no changes. A few things are now refused or behave differently:"</p>
                <ul>
                    <li>"A relative " <code>"@import"</code> " in " <code>"styles/"</code> " is a build error. Every file in " <code>"styles/"</code> " is already in the bundle; import files from " <code>"public/"</code> " from the site root, like " <code>"@import \"/print.css\";"</code> "."</li>
                    <li>"A relative " <code>"url(...)"</code> " in " <code>"styles/"</code> " is now rewritten from " <code>"styles/"</code> " as the site root. In " <code>"styles/pages/card.css"</code> ", " <code>"url(../images/card.png)"</code> " means " <code>"/images/card.png"</code> "."</li>
                    <li>"A " <code>"<textarea>"</code> " with text and a " <code>"{value}"</code> " mixed is a compile error. Write one value, such as " <code>"{format!(...)}"</code> "."</li>
                    <li><code>"coldforge new"</code> " refuses project names that are Rust keywords."</li>
                </ul>
                <p>"Coldforge is pre-alpha: expect breaking changes before 0.1."</p>

                <h2 id="read-more">"Read more"</h2>
                <ul>
                    <li><a href={Route::DocsStreaming}>"Streaming and caching in the docs"</a></li>
                    <li><a href={format!("{}#styles", Route::DocsConfiguration)}>"Styles, with URLs and imports"</a></li>
                    <li><a href={Route::DocsCli}>"The CLI, with --bin and --help"</a></li>
                    <li><a href={format!("{GITHUB}/pull/79")}>"The pull request: 26 fixes, streaming and caching (#79)"</a></li>
                    <li><a href={Route::BlogColdforge005}>"The 0.0.5 release: island lists, SQLite and a security audit"</a></li>
                    <li><a href={Route::Roadmap}>"What comes next, on the roadmap"</a></li>
                </ul>
            </article>
        </main>
    }
}
