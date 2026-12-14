//! Server-rendered Rust pages that ship no JavaScript, measured against Next.js: the same text
//! page and the same counter in both, counted file by file and timed on a throttled phone.

use coldforge::prelude::*;

use crate::_components::ui::*;
use crate::{GITHUB, Route};

/// Every file each framework sent for a two-line /about page: framework, files of code, code
/// raw, code over the wire (gzip), and the whole page over the wire.
const ABOUT: [(&str, &str, &str, &str, &str); 2] = [
    ("Next.js 16.5.1", "5 JavaScript files", "449.6 KB", "134.1 KB", "135.9 KB"),
    ("Coldforge", "none", "0 KB", "0 KB", "0.8 KB"),
];

/// The same page with one counter button: framework, code over the wire, first paint, and when
/// the button first answered a click (medians of 7 runs, Slow 4G, CPU slowed 4 times).
const COUNTER: [(&str, &str, &str, &str); 2] = [
    ("Next.js 16.5.1", "134.5 KB", "300 ms", "1,327 ms"),
    ("Coldforge", "37.4 KB", "616 ms", "957 ms"),
];

const ABOUT_PAGE: &str = r#"#[page]
fn page() -> View {
    view! {
        <h1>"About"</h1>
        <p>"This page is text only. Nothing on it needs to run in the browser."</p>
    }
}"#;

const ACTION: &str = r#"#[action]
async fn subscribe(Form(form): Form<Subscribe>) -> Result<Redirect> {
    newsletter::add(&form.email).await?;
    Ok(Redirect::back())
}

// In the page: a plain form. It posts, the server answers, the browser follows the redirect.
view! {
    <ActionForm action={subscribe}>
        <input type="email" name="email" required />
        <button>"Subscribe"</button>
    </ActionForm>
}"#;

#[page]
fn page() -> View {
    let post = crate::blog::post(&Route::BlogPagesWithoutJavascript);
    let (published, date) = post.map_or(("", ""), |post| (post.published, post.date));
    view! {
        <main class="blog">
            <article class="prose post">
                <p class="crumbs"><a href={Route::Blog}>"Blog"</a> <span>"/"</span> "Measured"</p>
                <h1>"Rust pages with no JavaScript, measured against Next.js"</h1>
                <p class="post-meta"><time datetime={published}>{date}</time></p>
                <p class="lede">
                    "The same two-line page, built for production in Next.js and in Coldforge. "
                    "Next.js sends 449.6 KB of JavaScript with it. Coldforge sends none. Here is "
                    "what each framework sent, file by file, and where Next.js was faster."
                </p>
                <ul class="facts">
                    <li><strong>"449.6 KB"</strong><span>"of JavaScript with a text-only page in Next.js"</span></li>
                    <li><strong class="accent">"0 KB"</strong><span>"of JavaScript with the same page in Coldforge"</span></li>
                    <li><strong>"0.8 KB"</strong><span>"for the whole Coldforge page, HTML and CSS, gzipped"</span></li>
                    <li><strong>"957 ms"</strong><span>"until a counter button worked on a slow phone, against 1,327 ms"</span></li>
                </ul>

                <h2 id="page">"The page"</h2>
                <p>
                    "An about page with a heading and one sentence. In Next.js it is a server "
                    "component, the App Router default, created with " <code>"create-next-app --empty"</code>
                    ". In Coldforge it is a page function:"
                </p>
                <Code file="app/about/page.rs" code={ABOUT_PAGE} />
                <p>"Both were built for production and served locally. A script counted every file the browser downloaded."</p>

                <h2 id="files">"What the browser downloaded"</h2>
                <div class="table">
                    <table>
                        <thead><tr><th>"Framework"</th><th>"Code"</th><th>"Raw"</th><th>"Gzipped"</th><th>"Whole page"</th></tr></thead>
                        <tbody>
                            {ABOUT.iter().map(|(name, files, raw, wire, all)| view! {
                                <tr><td>{*name}</td><td>{*files}</td><td>{*raw}</td><td>{*wire}</td><td><strong>{*all}</strong></td></tr>
                            }).collect::<Vec<_>>()}
                        </tbody>
                    </table>
                </div>
                <p>
                    "A server component sends no JavaScript of its own, but the page still loads "
                    "React and the Next.js router, which handle navigation and any client "
                    "component added later. A Coldforge page is HTML and CSS until it holds "
                    "something interactive. Links load the next page, as links do."
                </p>

                <h2 id="counter">"Add one button"</h2>
                <p>
                    "Then the same page with one counter. In Next.js it is a client component. In "
                    "Coldforge it is " <a href={Route::DocsIslands}>"an island"</a> ": a Rust "
                    "component compiled to WebAssembly, loaded only because it is on the page. "
                    "Both were timed seven times on Chromium's Slow 4G profile with the CPU "
                    "slowed four times, like a cheap phone:"
                </p>
                <div class="table">
                    <table>
                        <thead><tr><th>"Framework"</th><th>"Code, gzipped"</th><th>"First paint"</th><th>"Button works"</th></tr></thead>
                        <tbody>
                            {COUNTER.iter().map(|(name, code, paint, works)| view! {
                                <tr><td>{*name}</td><td>{*code}</td><td>{*paint}</td><td><strong>{*works}</strong></td></tr>
                            }).collect::<Vec<_>>()}
                        </tbody>
                    </table>
                </div>
                <p>
                    <strong>"Next.js painted first"</strong> ", at 300 ms against 616 ms, so this is "
                    "not a win on every number. But its button stayed dead for about a second "
                    "after it appeared, while React loaded and hydrated. The Coldforge button "
                    "worked 370 ms sooner, with a quarter of the code."
                </p>

                <h2 id="forms">"Forms without JavaScript"</h2>
                <p>
                    "Most of what a site does without JavaScript is links and forms. A Coldforge "
                    <a href={Route::DocsActions}>"action"</a> " is a server function a plain form "
                    "posts to, checked with a signed CSRF token:"
                </p>
                <Code code={ACTION} />
                <p>
                    "With JavaScript off it is an ordinary post and redirect. When islands are on "
                    "the page, the same form is sent with fetch, so islands keep their state."
                </p>

                <h2 id="this-site">"This site is the third example"</h2>
                <p>
                    "coldforge.app is built with Coldforge and sends no JavaScript on any page, "
                    "docs and blog included. Its test suite checks that: the only " <code>"<script>"</code>
                    " a page may hold is structured data for search engines, which never runs."
                </p>
                <Note>
                    <p>
                        <strong>"How this was measured."</strong> " On 12 December 2026, on one "
                        "Windows laptop. Next.js 16.5.1 from " <code>"create-next-app --empty"</code>
                        ", built with " <code>"next build"</code> " and run with " <code>"next start"</code>
                        ". Coldforge built from its repository that day, before 0.0.5. Sizes count every "
                        "file Chromium downloaded, raw and as sent over the wire. Timings are "
                        "medians of seven Playwright runs. Only these two pages were compared: a "
                        "real app adds its own code on both sides."
                    </p>
                </Note>

                <h2 id="read-more">"Read more"</h2>
                <ul>
                    <li><a href={Route::CompareNextjs}>"Coldforge and Next.js side by side"</a></li>
                    <li><a href={Route::DocsIslands}>"Islands: interactive parts in Rust"</a></li>
                    <li><a href={Route::DocsActions}>"Actions and forms that work without JavaScript"</a></li>
                    <li><a href={Route::BlogStreamingMeasured}>"Streaming HTML in Rust, measured"</a></li>
                    <li><a href={GITHUB}>"Coldforge on GitHub"</a></li>
                </ul>
                <p class="trademark">{crate::TRADEMARK}</p>
            </article>
        </main>
    }
}
