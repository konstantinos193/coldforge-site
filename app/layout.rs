use coldforge::axum::Extension;
use coldforge::axum::http::Uri;
use coldforge::prelude::*;

use crate::{GITHUB, Route, TRADEMARK, seo};

// `error` is set while `not_found.rs` or `error.rs` shows. The framework renders `not_found.rs`
// at its folder's URL (`/`), so going by `uri` would give a missing page the home page's
// canonical URL, social card and structured data.

/// Every page's title, description, canonical URL and social card, from [`seo::PAGES`].
pub fn metadata(uri: Uri, error: Option<Extension<PageError>>) -> Metadata {
    match error {
        Some(_) => seo::base(),
        None => seo::metadata(uri.path()),
    }
}

#[layout]
async fn layout(children: Children, uri: Uri, error: Option<Extension<PageError>>) -> View {
    let path = uri.path();
    let docs = if path.starts_with("/docs") {
        "active"
    } else {
        ""
    };
    let compare = if path.starts_with(&Route::Compare.href()) {
        "active"
    } else {
        ""
    };
    let roadmap = if path == Route::Roadmap.href() {
        "active"
    } else {
        ""
    };
    let blog = if path.starts_with(&Route::Blog.href()) {
        "active"
    } else {
        ""
    };
    // Open Graph's article dates, which `Metadata` cannot write (it prefixes `og:`).
    let published = error
        .is_none()
        .then(|| seo::page(path).and_then(seo::Page::post))
        .flatten()
        .map(|post| view! { <meta property="article:published_time" content={post.published} /> });
    let structured_data = error.is_none().then(|| seo::json_ld(path)).flatten();
    // `view!` cannot take an attribute named `as` (a Rust keyword), so this tag is written out.
    let font_preload = Html::trusted(
        r#"<link rel="preload" href="/fonts/inter-latin.woff2" as="font" type="font/woff2" crossorigin media="(width > 640px)">"#,
    );
    // The home page's headings are set in JetBrains Mono, and fonts here only show if they arrive
    // in time (font-display: optional). Without this a first visit often gets the fallback font.
    let mono_preload = (path == Route::Home.href()).then(|| {
        Html::trusted(
            r#"<link rel="preload" href="/fonts/jetbrains-mono-latin.woff2" as="font" type="font/woff2" crossorigin>"#,
        )
    });
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <meta name="theme-color" content="#000000" />
                <Head />
                {structured_data}
                {published}
                <link rel="alternate" type="application/rss+xml" title="Coldforge blog" href="/blog/feed.xml" />
                <link rel="icon" href="/favicon.ico" sizes="48x48" />
                <link rel="icon" href="/favicon.svg" type="image/svg+xml" />
                <link rel="apple-touch-icon" href="/apple-touch-icon.png" />
                {font_preload}
                {mono_preload}
                <link rel="stylesheet" href="/styles.css" />
            </head>
            <body>
                <header class="site-header">
                    <div class="header-inner">
                        <a class="brand" href={Route::Home}>
                            <img src="/logo.svg" alt="" width="24" height="24" />
                            <span>"Coldforge"</span>
                            <span class="version">"pre-alpha"</span>
                        </a>
                        <nav class="site-nav">
                            <a class={docs} href={Route::Docs}>"Docs"</a>
                            <a class={compare} href={Route::Compare}>"Compare"</a>
                            <a class={roadmap} href={Route::Roadmap}>"Roadmap"</a>
                            <a class={blog} href={Route::Blog}>"Blog"</a>
                            <a href={format!("{GITHUB}/tree/main/examples")}>"Examples"</a>
                        </nav>
                        <div class="header-end">
                            <a class="icon-link" href={GITHUB} aria-label="GitHub">"GitHub"</a>
                            <a class="button small light" href={Route::Docs}>"Get started"</a>
                            <details class="menu">
                                <summary aria-label="Menu"><span class="burger"></span></summary>
                                <nav class="menu-panel">
                                    <a href={Route::Home}>"Home"</a>
                                    <a class={docs} href={Route::Docs}>"Docs"</a>
                                    <a class={compare} href={Route::Compare}>"Compare"</a>
                                    <a class={roadmap} href={Route::Roadmap}>"Roadmap"</a>
                                    <a class={blog} href={Route::Blog}>"Blog"</a>
                                    <a href={format!("{GITHUB}/tree/main/examples")}>"Examples"</a>
                                    <a href={GITHUB}>"GitHub"</a>
                                </nav>
                            </details>
                        </div>
                    </div>
                </header>
                {children}
                <footer class="site-footer">
                    <div class="footer-inner">
                        <div class="footer-brand">
                            <a class="brand" href={Route::Home}>
                                <img src="/logo.svg" alt="" width="22" height="22" />
                                <span>"Coldforge"</span>
                            </a>
                            <p>"Built with Coldforge. This page ships no JavaScript."</p>
                            <p class="trademark">{TRADEMARK}</p>
                        </div>
                        <div class="footer-col">
                            <h2>"Learn"</h2>
                            <a href={Route::Docs}>"Getting started"</a>
                            <a href={Route::DocsRouting}>"Routing"</a>
                            <a href={Route::DocsComponents}>"Components"</a>
                            <a href={Route::DocsActions}>"Actions and forms"</a>
                            <a href={Route::DocsDeploying}>"Deploying"</a>
                        </div>
                        <div class="footer-col">
                            <h2>"Compare"</h2>
                            <a href={Route::Compare}>"Rust web frameworks"</a>
                            <a href={Route::CompareAxum}>"Coldforge vs Axum"</a>
                            <a href={Route::CompareLeptos}>"Coldforge vs Leptos"</a>
                            <a href={Route::CompareNextjs}>"Coldforge vs Next.js"</a>
                            <a href={Route::CompareAxumVsActixWeb}>"Axum vs Actix Web"</a>
                            <a href={Route::CompareLeptosVsDioxus}>"Leptos vs Dioxus"</a>
                        </div>
                        <div class="footer-col">
                            <h2>"Project"</h2>
                            <a href={Route::Roadmap}>"Roadmap"</a>
                            <a href={Route::Blog}>"Blog"</a>
                            <a href={GITHUB}>"GitHub"</a>
                            <a href={format!("{GITHUB}/blob/main/CONTRIBUTING.md")}>"Contributing"</a>
                            <a href={format!("{GITHUB}/blob/main/SECURITY.md")}>"Security"</a>
                        </div>
                        <div class="footer-col">
                            <h2>"License"</h2>
                            <p>"MIT or Apache-2.0, at your option."</p>
                        </div>
                    </div>
                </footer>
            </body>
        </html>
    }
}
