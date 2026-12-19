//! The 0.0.9 release post.

use coldforge::prelude::*;

use crate::_components::ui::*;
use crate::highlight::Lang;
use crate::{GITHUB, Route};

const CHART: &str = r#"#[page(static)]
async fn page() -> View {
    let weeks: Vec<Week> = occupancy().await;
    view! {
        <JsIsland src="./js/Occupancy.jsx" props={Occupancy { weeks: &weeks }} load="visible">
            <table>{rows(&weeks)}</table>
        </JsIsland>
    }
}"#;

const SIZES: &str = r#"$ coldforge build
npm chunk                 size     gzipped
./js/Occupancy.jsx    451.6 KB    134.4 KB
framework              13.0 KB      5.5 KB
loader                  1.7 KB      1.0 KB"#;

const EXPORT: &str = r#"coldforge build --prerender dist"#;

const REDIS: &str = r#"[dependencies]
coldforge = { version = "0.0.9", features = ["redis"] }

# then, on every instance
COLDFORGE_REDIS_URL=redis://cache:6379"#;

const UPGRADE: &str = r#"cargo install coldforge-cli --version 0.0.9 --locked
cargo add coldforge@0.0.9"#;

#[page]
fn page() -> View {
    let post = crate::blog::post(&Route::BlogColdforge009);
    let (published, date) = post.map_or(("", ""), |post| (post.published, post.date));
    view! {
        <main class="blog">
            <article class="prose post">
                <p class="crumbs"><a href={Route::Blog}>"Blog"</a> <span>"/"</span> "Release"</p>
                <h1>"Coldforge 0.0.9: npm components, markup hot reload and Redis"</h1>
                <p class="post-meta"><time datetime={published}>{date}</time></p>
                <p class="lede">
                    "A chart or a date picker can now come from npm and sit on a Rust page. An "
                    "edit to the HTML in " <code>"view!"</code> " shows in the browser without a "
                    "rebuild. And a site can be written out as a folder of HTML, or run on several "
                    "servers that share one cache."
                </p>
                <ul class="facts">
                    <li><strong class="accent">"<JsIsland>"</strong><span>"Preact or React components from npm"</span></li>
                    <li><strong>"160 ms"</strong><span>"from saving an HTML edit to seeing it"</span></li>
                    <li><strong>"1 KB"</strong><span>"loader, gzipped, only on pages with a component"</span></li>
                    <li><strong>"0 Node"</strong><span>"in production: it only builds"</span></li>
                </ul>
                <p>
                    "0.0.8 was never published on its own: its fixes (#102) ship in this release."
                </p>

                <h2 id="npm">"Components from npm"</h2>
                <p>
                    "Some things are better taken from npm than written again. "
                    <code>"<JsIsland>"</code> " mounts a component in the browser over HTML the "
                    "server rendered, so readers without JavaScript and search engines still get "
                    "the table under the chart."
                </p>
                <Code file="app/rooms/page.rs" code={CHART} />
                <ul>
                    <li>"esbuild bundles each component into a chunk of its own at build time, named by its content hash. Preact is the default; React libraries work through its compatibility layer."</li>
                    <li>"A page without a " <code>"<JsIsland>"</code> " loads no JavaScript for it."</li>
                    <li>"A Rust island can listen for a component's events, typed, with " <code>"on_js_event"</code> "."</li>
                    <li><code>"coldforge new --js"</code> " starts a project with one component and a Dockerfile stage for npm."</li>
                </ul>
                <p>
                    <code>"coldforge build"</code> " prints what each component costs a page, and "
                    <code>"budget_kb"</code> " fails the build when one costs too much:"
                </p>
                <Code lang={Lang::Plain} file="Terminal" code={SIZES} />

                <h2 id="hot-reload">"HTML edits without a rebuild"</h2>
                <p>
                    <code>"coldforge dev"</code> " now tells an edit to the markup inside "
                    <code>"view!"</code> " from an edit to the code around it. Markup goes "
                    "straight to the running app: on Linux the change shows 160 ms after the save, "
                    "150 ms of it the save debounce. A code edit still rebuilds, in 1.6 s on the "
                    "hello example."
                </p>

                <h2 id="export">"A folder of HTML"</h2>
                <p>
                    "Every " <code>"#[page(static)]"</code> " page, and the files in "
                    <code>"public/"</code> ", can be written out for any static host or CDN. Pages "
                    "with parameters list theirs with a function: " <code>"static(params = guides)"</code>
                    ". Pages with forms are left out, since they need the server."
                </p>
                <Code lang={Lang::Shell} file="Terminal" code={EXPORT} />

                <h2 id="redis">"Several servers, one cache"</h2>
                <p>
                    "With the " <code>"redis"</code> " feature and " <code>"COLDFORGE_REDIS_URL"</code>
                    ", instances share cached pages and values, " <code>"revalidate_tag"</code>
                    " reaches all of them, and sessions can live in Redis."
                </p>
                <Code code={REDIS} />

                <h2 id="smaller-changes">"Smaller changes"</h2>
                <ul>
                    <li>"Sessions: " <code>"session.renew()"</code> " on sign-in, and sessions the server can end early with a store."</li>
                    <li>"Files in " <code>"public/"</code> " get a content hash, and " <code>"asset!"</code> " gives the hashed URL."</li>
                    <li>"HTTPS certificates reload without a restart."</li>
                    <li>"Rate limits are set in " <code>"coldforge.toml"</code> " and cover " <code>"route.rs"</code> " handlers too."</li>
                    <li>"In-order streaming, for readers without JavaScript, and " <code>"not_found.rs"</code> " sees the address that was asked for."</li>
                    <li>"A failed post sends the browser back to its page, so the address bar never shows an action's URL."</li>
                    <li>"The islands script lost its comments and indentation: 10.0 KB to 8.0 KB in the hello example."</li>
                </ul>

                <h2 id="upgrade">"Upgrade to 0.0.9"</h2>
                <Code lang={Lang::Shell} file="Terminal" code={UPGRADE} />
                <p>
                    "Everything new is opt in. Redis needs the " <code>"redis"</code> " feature, "
                    "and npm components need Node while building."
                </p>
                <p>"Coldforge is pre-alpha: expect breaking changes before 0.1."</p>

                <h2 id="read-more">"Read more"</h2>
                <ul>
                    <li><a href={Route::DocsNpm}>"npm components in the docs"</a></li>
                    <li><a href={format!("{}#export", Route::DocsStreaming)}>"Exporting a folder of HTML, and Redis, in the docs"</a></li>
                    <li><a href={format!("{GITHUB}/releases/tag/v0.0.9")}>"The full release notes"</a></li>
                    <li><a href={format!("{GITHUB}/pull/105")}>"The pull request: npm components, markup hot reload, prerendering and Redis (#105)"</a></li>
                    <li><a href={Route::BlogColdforge007}>"The 0.0.7 release: loading.rs and static pages"</a></li>
                    <li><a href={Route::Roadmap}>"What comes next, on the roadmap"</a></li>
                </ul>
            </article>
        </main>
    }
}
