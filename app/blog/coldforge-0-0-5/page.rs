//! The 0.0.5 release post.

use coldforge::prelude::*;

use crate::_components::ui::*;
use crate::highlight::Lang;
use crate::{GITHUB, Route};

/// The islands download: release, wasm KB, script KB, wasm and script as a share of the 64 KB
/// axis. The budget line sits at 60 KB, 93.75% of it.
const BUNDLE: [(&str, &str, &str, &str, &str, &str); 2] = [
    ("0.0.4", "58.8 KB", "53.0 KB", "5.9 KB", "82.8%", "9.2%"),
    ("0.0.5", "49.9 KB", "42.9 KB", "7.0 KB", "67.0%", "10.9%"),
];

/// What happens to each row when the list 1, 2, 3 becomes 2, 1, 4: key, place, what it means and
/// the chip's class.
const ROWS: [(&str, &str, &str, &str); 4] = [
    ("1", "1st to 2nd", "kept and moved down", "kchip"),
    ("2", "2nd to 1st", "kept and moved up, still ticked", "kchip"),
    ("3", "3rd to gone", "removed, with its signals", "kchip none"),
    ("4", "new, 3rd", "created", "kchip fresh"),
];

/// The nine fixes from the audit: what it is about, the title and one sentence.
const FIXES: [(&str, &str, &str); 9] = [
    (
        "Middleware",
        "A failed action goes through middleware",
        "The page an action shows again after an error now runs through app/middleware.rs, so a form cannot reach a page the middleware guards. The CVE-2025-29927 class.",
    ),
    (
        "Redirects",
        "Redirects stay on your site",
        "Redirect collapses leading slashes, so a typed route with an empty first segment cannot become //host. The CVE-2020-15242 class.",
    ),
    (
        "Cookie tossing",
        "CSRF refuses same-site posts",
        "Sec-Fetch-Site: same-site is refused as well as cross-site. Over HTTPS the cookies are named __Host-cf_csrf and __Host-cf_session, which a sibling subdomain cannot set. The CVE-2026-27978 class.",
    ),
    (
        "HTTP/2",
        "No h2c, and idle HTTP/2 closes",
        "The plain port speaks HTTP/1.1 only. Over TLS, an HTTP/2 connection with no request in flight for 10 seconds gets a GOAWAY and closes.",
    ),
    (
        "Dev server",
        "The reload stream trusts private origins only",
        "With HOST=0.0.0.0, coldforge dev accepted an Origin from any address, so a public page could read compile errors. The CVE-2025-48068 class.",
    ),
    (
        "URLs",
        "javascript: URLs are blocked",
        "A dynamic href, src, action, formaction or poster that starts with javascript: or vbscript: (or data: in a navigation attribute) is written as about:blank#blocked.",
    ),
    (
        "Script and style",
        "No dynamic content in script or style",
        "It is a compile error, pointing at the expression. HTML escaping does not stop text from running as code in those elements.",
    ),
    (
        "SVG",
        "SVG files from public/ are sandboxed",
        "They are served with a Content-Security-Policy that sandboxes them, so opening one directly cannot run script on your origin.",
    ),
    (
        "Caching",
        "Error answers are never cached",
        "Every answer with a status of 400 or more gets Cache-Control: no-store, unless the app set its own.",
    ),
];

const EACH: &str = r#"#[island]
pub fn Checklist(tasks: Vec<Task>) -> View {
    let tasks = signal(tasks);
    let shown = signal(true);
    let toggle = move |_| shown.update(|on| *on = !*on);
    view! {
        <button on:click={toggle}>"Hide or show"</button>
        {move || shown.get().then(|| view! {
            <ul>
                {each(move || tasks.get(), |task| task.id, move |task| view! {
                    <li><input type="checkbox" /> {task.text}</li>
                })}
            </ul>
        })}
    }
}"#;

const JS: &str = r#"use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = "export function shout(s) { alert(s); }")]
extern "C" {
    fn shout(text: &str);
}

// islands/js/clipboard.js is an ES module.
#[wasm_bindgen(module = "/js/clipboard.js")]
extern "C" {
    fn copy(text: &str);
}"#;

const TAILWIND: &str = r#"@import "tailwindcss";"#;

const UPGRADE: &str = r#"rustup update stable          # Rust 1.100 or newer
cargo install coldforge-cli --version 0.0.5 --locked
cargo add coldforge@0.0.5"#;

const UPLOAD: &str = r#"[server]
max_upload_bytes = 20971520   # 20 MiB; the default is 10 MiB"#;

#[page]
fn page() -> View {
    let post = crate::blog::post(&Route::BlogColdforge005);
    let (published, date) = post.map_or(("", ""), |post| (post.published, post.date));
    view! {
        <main class="blog">
            <article class="prose post">
                <p class="crumbs"><a href={Route::Blog}>"Blog"</a> <span>"/"</span> "Release"</p>
                <h1>"Coldforge 0.0.5: island lists, SQLite and a security audit"</h1>
                <p class="post-meta"><time datetime={published}>{date}</time></p>
                <p class="lede">
                    "Islands can now show, hide and repeat parts of a page, and the islands "
                    "download is about 9 KB smaller than in 0.0.4. " <code>"coldforge new"</code> " can set up "
                    "islands or SQLite for you, and Tailwind works without Node. We also tried every "
                    "class of Next.js security advisory against Coldforge and fixed nine things."
                </p>
                <ul class="facts">
                    <li><strong class="accent">"49.9 KB"</strong><span>"islands download, gzipped. It was 58.8 KB."</span></li>
                    <li><strong>"2"</strong><span>"new starters in coldforge new: islands and SQLite"</span></li>
                    <li><strong>"9"</strong><span>"fixes from the security audit"</span></li>
                    <li><strong>"1.100"</strong><span>"the minimum Rust version"</span></li>
                </ul>

                <h2 id="islands-structure">"Islands show, hide and repeat parts of the page"</h2>
                <p>
                    "Until now an island's " <code>"{move || ...}"</code> " could only return text. "
                    "It can now return a view, an " <code>"Option"</code> " or a " <code>"Vec"</code>
                    ". When the closure runs again, what it showed is removed, together with the "
                    "signals, effects and listeners it created, and the new view takes its place. "
                    "That is show and hide."
                </p>
                <p>
                    <code>"each(items, key, view)"</code> " keeps a list in step with a signal. "
                    "Rows are matched by key. A row that stays keeps its nodes and its state, such "
                    "as a ticked box, typed text or focus, and is moved into place. New keys get new "
                    "rows. Rows whose key is gone are removed, with their signals."
                </p>
                <Code file="islands/src/lib.rs" code={EACH} />
                <figure class="figure">
                    <div class="figure-visual">
                        <div class="keymap">
                            <span class="keymap-head">"Key"</span>
                            <span class="keymap-head">"Place"</span>
                            <span class="keymap-head">"What happens"</span>
                            {ROWS.iter().map(|(key, place, what, class)| view! {
                                <span class="kchip">"id " <b>{*key}</b></span>
                                <span class={*class}>{*place}</span>
                                <span class="keymap-note">{*what}</span>
                            }).collect::<Vec<_>>()}
                        </div>
                    </div>
                    <figcaption>"The list was 1, 2, 3 and becomes 2, 1, 4. The key decides what a row is, so moving a task up moves the same row. It does not make a new row with the old text."</figcaption>
                </figure>
                <p>
                    "The hello example has a list like this at " <code>"/counter/list"</code>
                    ". Below, the second task is ticked, then moved up. Its box is still ticked "
                    "afterwards, because the row is the same row. A browser test in CI checks it "
                    "with a node that was tagged before the move."
                </p>
                <figure class="figure">
                    <div class="figure-visual shots">
                        <img src="/blog/list-before.png" width="340" height="292" loading="lazy"
                            alt="The checklist island with three tasks. The second one, Clean the windows, is ticked." />
                        <img src="/blog/list-after.png" width="340" height="292" loading="lazy"
                            alt="The same list after pressing Up on the second task: Clean the windows is now first, and still ticked." />
                    </div>
                    <figcaption>"The list island in the hello example, before and after the Up button on the ticked row. The page did not render again, and no row was created."</figcaption>
                </figure>
                <p>
                    <code>"on_cleanup(f)"</code> " runs " <code>"f"</code> " when the effect that "
                    "registered it runs again, or when the part or row that owns it goes. Use it "
                    "for timers and listeners of your own."
                </p>

                <h2 id="bundle">"A smaller download"</h2>
                <p>
                    "The hello example's islands were 58.8 KB gzipped in 0.0.3 and 0.0.4, close to "
                    "the 60 KB budget. A quarter of the WebAssembly was " <code>"serde_json"</code>
                    ": its reader, its error messages and the float printer. The browser now reads "
                    "props and action replies with a small reader of its own, whose errors are fixed "
                    "strings, and writes an action's input straight to form fields. "
                    <code>"serde_json"</code> " is a dependency of the server only."
                </p>
                <p>
                    "That brought the download to 45.5 KB. Views and lists then added code, "
                    "and the total is now 49.9 KB, with all of it in."
                </p>
                <figure class="figure">
                    <div class="figure-visual">
                        <div class="bars">
                            <div class="bars-head">
                                <span></span>
                                <span><b>"60 KB budget"</b></span>
                            </div>
                            {BUNDLE.iter().map(|(release, total, wasm, script, wasm_w, script_w)| view! {
                                <div class="bar-row">
                                    <span class="bar-name">{*release}<small>{*total}</small></span>
                                    <div class="bar-track">
                                        <span class="bar-seg bar-wasm" style={format!("--w: {wasm_w}")}>{*wasm}</span>
                                        <span class="bar-seg bar-js" style={format!("--w: {script_w}")} title={*script}></span>
                                    </div>
                                </div>
                            }).collect::<Vec<_>>()}
                            <div class="bars-key">
                                <span class="key-wasm">"WebAssembly"</span>
                                <span class="key-js">"script, 5.9 KB then, 7.0 KB now"</span>
                            </div>
                        </div>
                    </div>
                    <figcaption>"What the browser downloads for all of hello's islands, gzipped as the server sends it, from a release build on 13 December 2026. The dashed line is the 60 KB budget that a release-only test enforces."</figcaption>
                </figure>
                <p>
                    "In release builds, " <code>"wasm-opt -Oz"</code> " runs when it is installed. "
                    "It saves about 3%, so nothing needs installing: " <code>"COLDFORGE_WASM_OPT"</code>
                    " names the binary, and " <code>"off"</code> " skips it. If it fails, the build "
                    "warns and keeps what wasm-bindgen wrote."
                </p>

                <h2 id="action-form">"<ActionForm> sends the form without a page load"</h2>
                <p>
                    "When the islands script is on the page, an " <code>"<ActionForm>"</code>
                    " is now sent with " <code>"fetch"</code> ". You write no island code for it. "
                    "The answer is the page the plain post would have produced, so the server "
                    "does not change."
                </p>
                <figure class="figure">
                    <div class="figure-visual">
                        <div class="paths">
                            <div class="flow-step"><span class="tok-tag">"<ActionForm>"</span>" submitted"</div>
                            <span class="flow-line"></span>
                            <span class="fork split"></span>
                            <div class="paths-pair">
                                <div class="paths-col">
                                    <span class="paths-label">"Islands script on the page"</span>
                                    <div class="flow-step accent">"fetch, same URL and method"</div>
                                    <div class="flow-step">"swap the body and the title"</div>
                                    <div class="flow-step">"scan for islands again"</div>
                                </div>
                                <div class="paths-col">
                                    <span class="paths-label">"No script, or JavaScript off"</span>
                                    <div class="flow-step">"native POST"</div>
                                    <div class="flow-step">"the browser loads the answer"</div>
                                </div>
                            </div>
                            <span class="paths-label fallback-label">"On any of these, the form is sent natively instead"</span>
                            <div class="fallbacks">
                                <span>"network error"</span>
                                <span>"answer is not HTML"</span>
                                <span>"403"</span>
                                <span>"413"</span>
                            </div>
                        </div>
                    </div>
                    <figcaption>"Two ways to the same answer. The fetch path keeps the window, and gives up to the native post whenever something looks wrong."</figcaption>
                </figure>
                <ul>
                    <li>"After " <code>"Invalid"</code> ", the address and the scroll position stay, the form shows its errors and what was typed, and the first field marked " <code>"aria-invalid"</code> " gets focus."</li>
                    <li>"After a redirect, the address becomes the final URL and the page scrolls to the top. The WebAssembly is not fetched again."</li>
                    <li>"A submit that an island already handled, like the booking island's call, is left alone. A second submit while one is in flight is ignored."</li>
                    <li>"Back and forward across pages the script swapped in reload the page for that address."</li>
                    <li>"Not yet: a way to opt out for one form, and changes to anything in " <code>"<head>"</code> " other than the title."</li>
                </ul>

                <h2 id="javascript">"JavaScript from an island"</h2>
                <p>
                    <code>"#[wasm_bindgen(inline_js = ...)]"</code> " and "
                    <code>"#[wasm_bindgen(module = \"/js/x.js\")]"</code> " now work. Each snippet "
                    "or file is served as an ES module of its own under "
                    <code>"/_cf/islands/snippets/"</code> ", with a content hash in the name and a "
                    "long cache lifetime. There is no bundler and no Node."
                </p>
                <Code file="islands/src/lib.rs" code={JS} />
                <p>
                    "One limit: a module cannot import another relative file. The build fails and "
                    "names the module and the import. Absolute URLs and bare names are left alone."
                </p>

                <h2 id="new-flags">"coldforge new: islands, SQLite and Tailwind"</h2>
                <p>
                    "Two flags, which combine, and Tailwind for any project. "
                    <code>"--islands"</code> " writes an " <code>"islands/"</code>
                    " crate with a counter and the build set up. It prints the "
                    <code>"rustup target add wasm32-unknown-unknown"</code> " line you need once. "
                    <code>"--db sqlite"</code> " writes a project with a database."
                </p>
                <figure class="figure">
                    <div class="figure-visual">
                        <ul class="flags">
                            <li>
                                <code>"coldforge new my-app"</code>
                                <small>"always"</small>
                                <ul>
                                    <li>"app/ with a page, a layout and not_found.rs"</li>
                                    <li>"styles/app.css"</li>
                                    <li>"coldforge.toml"</li>
                                    <li>"a distroless Dockerfile"</li>
                                </ul>
                            </li>
                            <li>
                                <code>"--islands"</code>
                                <small>"for parts that run in the browser"</small>
                                <ul>
                                    <li>"islands/ crate"</li>
                                    <li>"a Counter on the home page"</li>
                                    <li>"the build-islands feature"</li>
                                    <li>"wasm target in the Dockerfile"</li>
                                </ul>
                            </li>
                            <li>
                                <code>"--db sqlite"</code>
                                <small>"for an app with data"</small>
                                <ul>
                                    <li>"sqlx, pinned with ="</li>
                                    <li>"migrations/, run at startup"</li>
                                    <li>"the pool in AppState"</li>
                                    <li>"a page that reads, an action that writes"</li>
                                </ul>
                            </li>
                        </ul>
                    </div>
                    <figcaption>"What each flag adds to a new project. The two flags together give a notes page with a counter on it."</figcaption>
                </figure>
                <p>
                    "The database starter reads and writes with bound parameters and "
                    "runtime-checked queries, so no " <code>"DATABASE_URL"</code> " is needed to "
                    "build. The migrations are embedded in the binary, so a deployed app needs no "
                    <code>"migrations/"</code> " folder. The database file lives in "
                    <code>"data/"</code> ", which git and Docker ignore, and the Dockerfile has a "
                    <code>"/data"</code> " volume."
                </p>
                <p>
                    "Tailwind needs only a stylesheet that imports it. Coldforge runs Tailwind's "
                    "standalone CLI at build time and puts the result in the hashed stylesheet, "
                    "minified in release builds."
                </p>
                <Code lang={Lang::Plain} file="styles/app.css" code={TAILWIND} />
                <p>
                    "It never downloads the CLI. It looks for it in " <code>"COLDFORGE_TAILWIND"</code>
                    ", then " <code>"[styles] tailwind"</code> " in " <code>"coldforge.toml"</code>
                    ", then on " <code>"PATH"</code> ". A missing binary fails the build and says "
                    "where to get it. Projects without Tailwind never need it."
                </p>

                <h2 id="smaller-changes">"Routes, limits and clearer compile errors"</h2>
                <p>
                    <code>"coldforge routes"</code> " now lists the " <code>"error.rs"</code> " and "
                    <code>"not_found.rs"</code> " pages, each with the URLs it covers. This is the "
                    "hello example:"
                </p>
                <figure class="figure">
                    <div class="figure-visual term-visual">
                        <div class="term">
                            <div class="term-bar"><i></i><i></i><i></i><span>"Terminal"</span></div>
                            <pre><span class="t-dim">"$ "</span>"coldforge routes
"<span class="t-dim">"METHOD     PATH                           SOURCE
"</span>"GET, HEAD  /                              app/page.rs
"<span class="t-hl">"error      /*                             app/error.rs
not_found  /*                             app/not_found.rs
"</span>"POST       /_cf/action/3de323734bba96e4   app/rooms/[id]/page.rs
GET, HEAD  /counter/list                  app/counter/list/page.rs
GET, HEAD  /rooms                         app/rooms/page.rs
"<span class="t-hl">"not_found  /rooms/*                       app/rooms/not_found.rs
"</span>"GET, HEAD  /rooms/{id}                    app/rooms/[id]/page.rs"</pre>
                        </div>
                    </div>
                    <figcaption>"The new rows are marked. A URL under " <code>"/rooms/"</code> " that matches no route shows the rooms folder's not-found page; any other shows the one at the top."</figcaption>
                </figure>
                <p>
                    "The upload limit is now yours to set. It is still 10 MiB by default, and "
                    "covers all the fields of one upload together:"
                </p>
                <Code lang={Lang::Toml} file="coldforge.toml" code={UPLOAD} />
                <p>
                    <code>"COLDFORGE_MAX_UPLOAD_BYTES"</code> " does the same from the environment."
                </p>
                <p>"Two mistakes now stop the build with a message that says what to do:"</p>
                <figure class="figure">
                    <div class="figure-visual term-visual">
                        <div class="term">
                            <div class="term-bar"><i></i><i></i><i></i><span>"cargo build"</span></div>
                            <pre><span class="t-err">"error[E0277]: `&str` is not an action\n"</span><span class="t-dim">" --> "</span>"app/rooms/page.rs:9:40\n"<span class="t-dim">"  |\n9 |     "</span>"<ActionForm action=\"/rooms\">\"Send\"</ActionForm>\n"<span class="t-dim">"  |                 "</span><span class="t-hl">"^^^^^^^^ expected a function marked `#[action]`\n"</span><span class="t-dim">"  = note: "</span>"mark the function with `#[action]` and put it in `page.rs`,\n          `layout.rs` or `actions.rs` under `app/`"</pre>
                        </div>
                        <div class="term">
                            <div class="term-bar"><i></i><i></i><i></i><span>"cargo build"</span></div>
                            <pre><span class="t-err">"error[E0277]: `sign` is an `#[action]` outside `app/`, so no route is\nmounted for it\n"</span><span class="t-dim">" --> "</span>"src/sign.rs:5:10\n"<span class="t-dim">"  |\n5 | "</span>"async fn sign() -> &'static str {\n"<span class="t-dim">"  |          "</span><span class="t-hl">"^^^^ this action would answer 404\n"</span><span class="t-dim">"  = note: "</span>"move the function into `page.rs`, `layout.rs`, `route.rs` or\n          `actions.rs` under `app/`, because the router only mounts\n          actions it finds there"</pre>
                        </div>
                    </div>
                    <figcaption>"A string given to " <code>"<ActionForm action>"</code> " (issue #19), and an " <code>"#[action]"</code> " that lives outside " <code>"app/"</code> " (issue #20), which used to answer 404 when posted. Shortened from the compiler's output."</figcaption>
                </figure>

                <h2 id="security">"A security audit, and nine fixes"</h2>
                <p>
                    "We went through every class of Next.js security advisory, 84 of them from 2017 "
                    "to December 2026, and tried each class against Coldforge as an attack test. "
                    "Each test names the advisories it stands for. Some run in process, and some "
                    "go over the wire (request smuggling, slow clients, traversal on Windows). "
                    "They live in " <code>"tests/security"</code> ". Nine of the classes found "
                    "something to fix."
                </p>
                <ol class="fixes">
                    {FIXES.iter().map(|(tag, title, text)| view! {
                        <li>
                            <span class="fixes-tag">{*tag}</span>
                            <strong>{*title}</strong>
                            <p>{*text}</p>
                        </li>
                    }).collect::<Vec<_>>()}
                </ol>
                <p>
                    "The compile error for dynamic content in " <code>"<script>"</code> " and "
                    <code>"<style>"</code> " reads like this:"
                </p>
                <figure class="figure">
                    <div class="figure-visual term-visual">
                        <div class="term">
                            <div class="term-bar"><i></i><i></i><i></i><span>"cargo build"</span></div>
                            <pre class="wrap"><span class="t-err">"error: dynamic content cannot go inside `<script>` or `<style>`: the text would run as code, and HTML escaping does not stop that. Put the value in a `data-` attribute and read it with `dataset`, or pass it to an island as a prop\n"</span><span class="t-dim">" --> "</span>"app/search/page.rs:7:29\n"<span class="t-dim">"  |\n7 | "</span>"    <script>{query}</script>\n"<span class="t-dim">"  |             "</span><span class="t-hl">"^^^^^^^"</span></pre>
                        </div>
                    </div>
                    <figcaption>"Pass the value in a data attribute, or as an island prop, and read it from there."</figcaption>
                </figure>
                <Note>
                    <p>
                        <strong>"One-time effect over HTTPS: "</strong>
                        "the new cookie names mean a visitor's old cookies are not read. They get a "
                        "fresh CSRF token on the next page view, a form left open across the deploy "
                        "is refused once (a reload fixes it), and sessions end once, so people are "
                        "signed out and flash messages are lost. Sealed session values are "
                        "unchanged, so rolling back works. Plain HTTP in development keeps the "
                        "old names."
                    </p>
                </Note>

                <h2 id="dependencies">"Dependencies, and Rust 1.100"</h2>
                <p>
                    "Every dependency is on its latest release again, and Rust 1.100 is the "
                    "minimum. " <code>"hyper-util"</code> " stays at 0.1.21 on purpose: 0.1.22 broke "
                    "the HTTP/1 header limit over TLS."
                </p>

                <h2 id="upgrade">"Upgrade to 0.0.5"</h2>
                <Code lang={Lang::Shell} file="Terminal" code={UPGRADE} />
                <p>
                    "Most apps need no code changes. The exceptions are code the new checks "
                    "refuse: an " <code>"#[action]"</code> " outside " <code>"app/"</code>
                    ", or dynamic content inside " <code>"<script>"</code> " or " <code>"<style>"</code>
                    ". The compiler says where. Raise " <code>"rust-version"</code>
                    " in your manifest if you set one. Coldforge is pre-alpha: expect breaking changes before 0.1."
                </p>
                <h2 id="read-more">"Read more"</h2>
                <ul>
                    <li><a href={Route::DocsIslands}>"Islands in the docs"</a></li>
                    <li><a href={Route::DocsActions}>"Actions and forms in the docs"</a></li>
                    <li><a href={Route::DocsCli}>"The CLI, with the new flags"</a></li>
                    <li><a href={Route::DocsConfiguration}>"Configuration, with the upload limit and Tailwind"</a></li>
                    <li><a href={format!("{GITHUB}/pull/63")}>"Reactive structure in islands (#63)"</a></li>
                    <li><a href={format!("{GITHUB}/pull/46")}>"<ActionForm> over fetch (#46)"</a></li>
                    <li><a href={format!("{GITHUB}/pull/47")}>"JavaScript from islands (#47)"</a></li>
                    <li><a href={format!("{GITHUB}/pull/36")}>"coldforge new --islands (#36)"</a></li>
                    <li><a href={format!("{GITHUB}/pull/48")}>"Latest Rust and dependencies (#48)"</a></li>
                    <li><a href={Route::BlogColdforge004}>"The 0.0.4 release: current dependencies, and answers that arrive"</a></li>
                    <li><a href={Route::Roadmap}>"What comes next, on the roadmap"</a></li>
                </ul>
            </article>
        </main>
    }
}
