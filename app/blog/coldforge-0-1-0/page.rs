//! The 0.1.0 release post.

use coldforge::prelude::*;

use crate::_components::ui::*;
use crate::highlight::Lang;
use crate::{GITHUB, Route};

const START: &str = r#"cargo install coldforge-cli --version 0.1.0 --locked
coldforge new my-app
cd my-app
coldforge dev"#;

const ENHANCE: &str = r#"<ActionForm action={sign_out} enhance={false}>
    <button>"Sign out"</button>
</ActionForm>"#;

const PARAMS: &str = r#"#[page(static(params = products))]
async fn page(Path(slug): Path<String>) -> Result<View> { /* ... */ }

async fn products(State(db): State<Db>) -> Result<Vec<crate::Route>> {
    let slugs = db.product_slugs().await?;
    Ok(slugs.into_iter().map(|slug| crate::Route::ProductsSlug { slug }).collect())
}"#;

const UPGRADE: &str = r#"cargo install coldforge-cli --version 0.1.0 --locked
cargo add coldforge@0.1.0"#;

#[page]
fn page() -> View {
    let post = crate::blog::post(&Route::BlogColdforge010);
    let (published, date) = post.map_or(("", ""), |post| (post.published, post.date));
    view! {
        <main class="blog">
            <article class="prose post">
                <p class="crumbs"><a href={Route::Blog}>"Blog"</a> <span>"/"</span> "Release"</p>
                <h1>"Coldforge 0.1.0: an API you can build on"</h1>
                <p class="post-meta"><time datetime={published}>{date}</time></p>
                <p class="lede">
                    "Until now any release could break your app. From 0.1.0 on, updates within "
                    "0.1 do not: a breaking change waits for 0.2. The release also fixes 13 "
                    "issues, most of them in npm components and static export."
                </p>
                <ul class="facts">
                    <li><strong class="accent">"0.1.x"</strong><span>"releases keep your app working"</span></li>
                    <li><strong>"1"</strong><span>"crate to depend on: coldforge"</span></li>
                    <li><strong>"13"</strong><span>"issues fixed since 0.0.9"</span></li>
                    <li><strong>"0 KB"</strong><span>"of JavaScript on a page with no island"</span></li>
                </ul>

                <h2 id="stable">"What stays the same through 0.1"</h2>
                <ul>
                    <li>"Everything in the " <a href="https://docs.rs/coldforge">"docs of the coldforge crate"</a> "."</li>
                    <li>"The file names in " <code>"app/"</code> ": " <code>"page.rs"</code> ", " <code>"layout.rs"</code> ", " <code>"loading.rs"</code> " and the rest."</li>
                    <li>"The settings in " <code>"coldforge.toml"</code> " and the " <code>"COLDFORGE_*"</code> " variables."</li>
                    <li>"The minimum Rust version, 1.100, and the major version of Axum."</li>
                </ul>
                <p>
                    "The other " <code>"coldforge-*"</code> " crates are internals and may change in any "
                    "release. Coldforge pins them to its own version, so " <code>"cargo update"</code>
                    " never mixes two."
                </p>
                <p>
                    "0.1 is still young. It runs this site, and few others yet. There is no "
                    "client-side navigation, image optimisation or routing by language: "
                    <a href={Route::Compare}>"see where another framework fits better"</a> "."
                </p>

                <h2 id="start">"Start a project"</h2>
                <Code lang={Lang::Shell} file="Terminal" code={START} />

                <h2 id="npm">"npm components that recover"</h2>
                <ul>
                    <li>"CSS a component imports is now loaded, before the component shows."</li>
                    <li>"A component that fails to load, or throws on its first render, leaves the server's HTML in place and tries again later."</li>
                    <li><code>"framework = \"react\""</code> " works. In 0.0.9 it never mounted anything."</li>
                    <li><code>"coldforge dev"</code> " watches every file a component is made of, wherever it is, and the lockfiles of npm, pnpm, Yarn and Bun."</li>
                </ul>

                <h2 id="static">"Static pages from your database"</h2>
                <p>
                    "The function that lists a static page's URLs can now take " <code>"State"</code>
                    " and return a " <code>"Result"</code> ":"
                </p>
                <Code file="app/products/[slug]/page.rs" code={PARAMS} />
                <p>
                    "Exporting into the same folder again removes the pages that are gone, and leaves "
                    "files you added yourself. Two files that would land on one path stop the export "
                    "before it writes anything."
                </p>

                <h2 id="forms">"Keep a form native"</h2>
                <p>
                    "On a page with an island, forms are sent without a page load. A form that should "
                    "always load the next page can now say so:"
                </p>
                <Code code={ENHANCE} />

                <h2 id="smaller-changes">"Smaller changes"</h2>
                <ul>
                    <li>"With Redis, each build keeps its own pages, so a new release never serves HTML that points at the last one's stylesheet."</li>
                    <li>"With Tailwind, a markup edit that uses a new class now rebuilds the stylesheet."</li>
                    <li>"The npm size report is printed on Windows too, and goes away with the last component."</li>
                </ul>

                <h2 id="upgrade">"Upgrade from 0.0.9"</h2>
                <Code lang={Lang::Shell} file="Terminal" code={UPGRADE} />
                <p>"Most apps need no code changes. Two things can stop yours from compiling:"</p>
                <ul>
                    <li><code>"coldforge::cache"</code> " now holds only what apps call, such as " <code>"cached"</code> " and " <code>"revalidate_tag"</code> ". The page cache's own types are private."</li>
                    <li>"The props of " <code>"<ActionForm>"</code> ", " <code>"<JsIsland>"</code> ", " <code>"<Await>"</code> " and " <code>"<Head />"</code> " can no longer be written as struct literals. Use them in " <code>"view!"</code> "."</li>
                </ul>

                <h2 id="read-more">"Read more"</h2>
                <ul>
                    <li><a href={Route::Docs}>"Install Coldforge and build a first page"</a></li>
                    <li><a href={format!("{GITHUB}/releases/tag/v0.1.0")}>"The full release notes"</a></li>
                    <li><a href={Route::BlogColdforge009}>"The 0.0.9 release: npm components, markup hot reload and Redis"</a></li>
                    <li><a href={Route::Roadmap}>"What comes next, on the roadmap"</a></li>
                </ul>
            </article>
        </main>
    }
}
