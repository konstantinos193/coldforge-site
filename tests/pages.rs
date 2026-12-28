//! The site's pages render, link to each other, and ship no JavaScript.

#![allow(clippy::unwrap_used, clippy::expect_used)] // Integration tests: panics are failures.

use coldforge::axum::body::{Body, to_bytes};
use coldforge::axum::http::{Request, StatusCode};
use site::Route;
use tower::ServiceExt;

async fn get(path: &str) -> (StatusCode, String) {
    let request = Request::get(path).body(Body::empty()).unwrap();
    let response = site::router().oneshot(request).await.unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), 1 << 22).await.unwrap();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

/// Every page, with a heading it must contain.
const PAGES: [(Route, &str); 39] = [
    (Route::Home, "in one Rust binary"),
    (Route::Home, "not affiliated with or endorsed by Vercel"),
    (
        Route::CompareNextjs,
        "Next.js is a trademark of Vercel, Inc.",
    ),
    (Route::Docs, "<h1>Installation</h1>"),
    (Route::DocsRouting, "<h1>Routing</h1>"),
    (Route::DocsLinks, "<h1>Faster links</h1>"),
    (Route::DocsAccounts, "<h1>Accounts and guards</h1>"),
    (Route::DocsJobs, "<h1>Jobs and email</h1>"),
    (Route::DocsLive, "<h1>Live pages</h1>"),
    (Route::DocsRouteHandlers, "<h1>Route handlers</h1>"),
    (Route::DocsComponents, "<h1>Components</h1>"),
    (Route::DocsIslands, "<h1>Islands</h1>"),
    (Route::DocsNpm, "<h1>npm components</h1>"),
    (Route::DocsActions, "<h1>Actions and forms</h1>"),
    (Route::DocsStreaming, "<h1>Streaming and caching</h1>"),
    (Route::DocsTesting, "<h1>Testing</h1>"),
    (Route::DocsConfiguration, "<h1>Configuration</h1>"),
    (Route::DocsDeploying, "<h1>Deploying</h1>"),
    (Route::DocsEncryption, "<h1>Post-quantum HTTPS</h1>"),
    (Route::Home, "Post-quantum HTTPS"),
    (Route::DocsCli, "<h1>CLI</h1>"),
    (Route::Compare, "<h1>Rust web frameworks compared</h1>"),
    (Route::CompareAxum, "<h1>Coldforge vs Axum</h1>"),
    (Route::CompareLeptos, "<h1>Coldforge vs Leptos</h1>"),
    (Route::CompareNextjs, "<h1>Coldforge vs Next.js</h1>"),
    (Route::CompareAxumVsActixWeb, "<h1>Axum vs Actix Web</h1>"),
    (Route::CompareLeptosVsDioxus, "<h1>Leptos vs Dioxus</h1>"),
    (Route::Roadmap, "<h1>Roadmap: 14 of 15 milestones done. "),
    (Route::Blog, "<h1>Blog</h1>"),
    (
        Route::BlogColdforge011,
        "<h1>Coldforge 0.1.1: accounts in one command</h1>",
    ),
    (
        Route::BlogColdforge010,
        "<h1>Coldforge 0.1.0: an API you can build on</h1>",
    ),
    (
        Route::BlogColdforge009,
        "<h1>Coldforge 0.0.9: npm components, markup hot reload and Redis</h1>",
    ),
    (
        Route::BlogColdforge007,
        "<h1>Coldforge 0.0.7: loading.rs and static pages</h1>",
    ),
    (
        Route::BlogStreamingMeasured,
        "<h1>Streaming HTML in Rust, measured</h1>",
    ),
    (
        Route::BlogPagesWithoutJavascript,
        "<h1>Rust pages with no JavaScript, measured against Next.js</h1>",
    ),
    (
        Route::BlogColdforge006,
        "<h1>Coldforge 0.0.6: streaming, caching and 26 fixes</h1>",
    ),
    (
        Route::BlogColdforge005,
        "<h1>Coldforge 0.0.5: island lists, SQLite and a security audit</h1>",
    ),
    (
        Route::BlogColdforge004,
        "<h1>Coldforge 0.0.4: current dependencies, and answers that arrive</h1>",
    ),
    (
        Route::BlogColdforge003,
        "<h1>Coldforge 0.0.3: Rust islands call server actions</h1>",
    ),
];

#[tokio::test]
async fn every_page_renders_without_scripts() {
    for (route, heading) in PAGES {
        let (status, html) = get(&route.href()).await;
        assert_eq!(status, StatusCode::OK, "{route}");
        assert!(html.contains(heading), "{route} lacks {heading}");
        // The one script is structured data for search engines, which never runs.
        assert_eq!(
            html.matches("<script").count(),
            html.matches(r#"<script type="application/ld+json">"#)
                .count(),
            "{route} ships a script"
        );
        assert!(
            html.contains(r#"<link rel="stylesheet" href="/styles.css">"#),
            "{route}"
        );
    }
}

#[tokio::test]
async fn sidebar_marks_the_current_page() {
    let (_, html) = get("/docs/testing").await;
    assert!(
        html.contains(r#"<a class="active" href="/docs/testing">Testing</a>"#),
        "{html}"
    );
    assert!(
        !html.contains(r#"<a class="active" href="/docs/routing">"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<span class="docs-menu-current">Testing</span>"#),
        "{html}"
    );
}

#[tokio::test]
async fn docs_pages_chain_from_installation_to_the_roadmap() {
    let mut path = Route::Docs.href();
    let mut seen = vec![path.clone()];
    loop {
        let (_, html) = get(&path).await;
        let Some((_, rest)) = html.split_once(r#"<a class="next" href=""#) else {
            break;
        };
        path = rest.split_once('"').unwrap().0.to_owned();
        assert!(!seen.contains(&path), "the chain loops at {path}");
        seen.push(path.clone());
    }
    assert_eq!(seen.last().unwrap(), &Route::Roadmap.href(), "{seen:?}");
    assert_eq!(seen.len(), 19, "{seen:?}");
}

#[tokio::test]
async fn roadmap_shows_every_milestone_and_the_latest_release() {
    let (_, html) = get(&Route::Roadmap.href()).await;
    for id in 0..=14 {
        assert!(
            html.contains(&format!(r#"<p class="milestone-id">M{id}</p>"#)),
            "M{id}"
        );
        assert!(
            html.contains(&format!(r##"<a href="#m{id}">"##)),
            "strip M{id}"
        );
    }
    // The help-wanted issues (#17 to #22) are all done, so the list is gone.
    assert!(!html.contains("/coldforge/issues/"));
    assert!(html.contains("<h1>Roadmap: 14 of 15 milestones done. <span>"));
    assert!(html.contains("10 releases on crates.io in 25 days"));
    assert!(html.contains(r#"<span class="forge-row-label">0.1.1  28 Dec</span>"#));
    assert!(html.contains("Updated 28 December 2026"));
    // Details open without JavaScript, and the milestone in progress (M14) starts open.
    assert_eq!(
        html.matches(r#"<details class="milestone-more""#).count(),
        15
    );
    assert_eq!(
        html.matches(r#"<details class="milestone-more" open>"#)
            .count(),
        1
    );
}

/// Every day from the first shipped change to the last is a column, release days in orange.
#[tokio::test]
async fn roadmap_chart_has_a_column_per_day() {
    let (_, html) = get(&Route::Roadmap.href()).await;
    assert_eq!(
        html.matches(r#"<div class="rm-day"#).count(),
        27,
        "2 to 28 December"
    );
    assert_eq!(
        html.matches(r#"<div class="rm-day release">"#).count(),
        9,
        "nine release days"
    );
    assert!(html.contains(r#"<span class="rm-day-version">0.0.6 0.0.7</span>"#));
}

#[tokio::test]
async fn unknown_urls_show_the_not_found_page() {
    for path in ["/no-such-page", "/docs/no-such-page", "/docs/routing/extra"] {
        let (status, html) = get(path).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
        assert!(html.contains("<h1>Page not found</h1>"), "{path}: {html}");
        assert!(html.contains(r#"class="site-header""#), "{path}: no layout");
        assert!(
            html.contains(r#"<meta name="robots" content="noindex, follow">"#),
            "{path}"
        );
        // The page renders at `/`, but must not claim to be the home page.
        assert!(!html.contains(r#"rel="canonical""#), "{path}");
        assert!(!html.contains("og:url"), "{path}");
        assert!(!html.contains("<script"), "{path}");
    }
}

/// The home page's own claim: under 20 KB of HTML, and the one script tag is JSON-LD, which
/// browsers do not run. Raise the number in `app/page.rs` and here together, or trim the page.
#[tokio::test]
async fn home_is_small_and_runs_no_script() {
    let (status, html) = get("/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("It is under 20 KB of HTML"), "the claim");
    assert!(html.len() < 20 * 1024, "home is {} bytes", html.len());
    let scripts: Vec<&str> = html
        .match_indices("<script")
        .map(|(at, _)| &html[at..])
        .collect();
    assert_eq!(scripts.len(), 1, "one script tag");
    assert!(scripts[0].starts_with(r#"<script type="application/ld+json">"#));
}

#[tokio::test]
async fn assets_are_served() {
    for path in [
        "/styles.css",
        "/logo.svg",
        "/favicon.svg",
        "/mark.svg",
        "/tokio.svg",
    ] {
        let (status, _) = get(path).await;
        assert_eq!(status, StatusCode::OK, "{path}");
    }
}

#[tokio::test]
async fn home_and_nav_lead_to_the_latest_post() {
    let (_, html) = get("/").await;
    assert!(
        html.contains(r#"<a class="forge-link" href="/blog/coldforge-0-1-1">Release notes</a>"#),
        "home announces the post"
    );
    assert!(html.contains(r#"<a class="" href="/blog">Blog</a>"#), "nav");

    let (_, html) = get("/blog").await;
    assert!(html.contains(r#"<a class="active" href="/blog">Blog</a>"#));
    assert!(html.contains(r#"<a class="post-card" href="/blog/coldforge-0-1-1">"#));
    assert!(html.contains(r#"<time datetime="2026-12-28">28 December 2026</time>"#));
    assert!(html.contains("<strong>0.1.1</strong>"), "the post's tile");
    let new = html.find("/blog/coldforge-0-1-1").expect("0.1.1 is listed");
    let first = html.find("/blog/coldforge-0-1-0").expect("0.1.0 is listed");
    let latest = html.find("/blog/coldforge-0-0-9").expect("0.0.9 is listed");
    assert!(new < first, "0.1.1 first");
    assert!(first < latest, "0.1.0 before 0.0.9");
    let newest = html.find("/blog/coldforge-0-0-7").expect("0.0.7 is listed");
    assert!(latest < newest, "0.0.9 before 0.0.7");
    let before = html.find("/blog/coldforge-0-0-6").expect("0.0.6 is listed");
    let previous = html.find("/blog/coldforge-0-0-5").expect("0.0.5 is listed");
    let middle = html.find("/blog/coldforge-0-0-4").expect("0.0.4 is listed");
    let oldest = html.find("/blog/coldforge-0-0-3").expect("0.0.3 is listed");
    assert!(
        newest < before && before < previous && previous < middle && middle < oldest,
        "newest first"
    );
}

#[tokio::test]
async fn post_images_have_alt_text_and_sizes() {
    let (_, html) = get("/blog/coldforge-0-0-3").await;
    for image in ["/blog/booking-invalid.png", "/blog/booking-done.png"] {
        let tag = html
            .split(&format!(r#"<img src="{image}""#))
            .nth(1)
            .and_then(|rest| rest.split_once('>'))
            .map(|(tag, _)| tag)
            .unwrap_or_else(|| panic!("{image} is not on the page"));
        assert!(
            tag.contains(r#"width="340" height="332""#),
            "{image}: {tag}"
        );
        assert!(tag.contains(r#"loading="lazy""#), "{image}: {tag}");
        let alt = tag.split_once(r#"alt=""#).map(|(_, alt)| alt).unwrap_or("");
        assert!(alt.len() > 60, "{image} needs a real description: {tag}");
    }
    assert_eq!(html.matches(r#"<figure class="figure">"#).count(), 4);

    for image in ["/blog/booking-invalid.png", "/blog/booking-done.png"] {
        let request = Request::get(image).body(Body::empty()).unwrap();
        let response = site::router().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{image}");
        assert_eq!(response.headers()["content-type"], "image/png", "{image}");
    }
}

#[tokio::test]
async fn the_0_0_5_post_has_sized_images_and_its_figures() {
    let (_, html) = get("/blog/coldforge-0-0-5").await;
    for image in ["/blog/list-before.png", "/blog/list-after.png"] {
        let tag = html
            .split(&format!(r#"<img src="{image}""#))
            .nth(1)
            .and_then(|rest| rest.split_once('>'))
            .map(|(tag, _)| tag)
            .unwrap_or_else(|| panic!("{image} is not on the page"));
        assert!(
            tag.contains(r#"width="340" height="292""#),
            "{image}: {tag}"
        );
        assert!(tag.contains(r#"loading="lazy""#), "{image}: {tag}");
        let alt = tag.split_once(r#"alt=""#).map(|(_, alt)| alt).unwrap_or("");
        assert!(alt.len() > 60, "{image} needs a real description: {tag}");

        let request = Request::get(image).body(Body::empty()).unwrap();
        let response = site::router().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{image}");
        assert_eq!(response.headers()["content-type"], "image/png", "{image}");
    }
    assert_eq!(html.matches(r#"<figure class="figure">"#).count(), 8);
    assert_eq!(
        html.matches(r#"<span class="fixes-tag">"#).count(),
        9,
        "nine fixes"
    );
}

#[tokio::test]
async fn every_page_names_the_feed_and_posts_carry_their_date() {
    let (_, html) = get("/docs").await;
    assert!(html.contains(
        r#"<link rel="alternate" type="application/rss+xml" title="Coldforge blog" href="/blog/feed.xml">"#
    ));
    assert!(!html.contains("article:published_time"));

    let (_, html) = get("/blog/coldforge-0-0-3").await;
    assert!(html.contains(r#"<meta property="article:published_time" content="2026-12-07">"#));
    assert!(html.contains(r#"<meta property="og:type" content="article">"#));
}

#[tokio::test]
async fn feed_is_rss_with_every_post() {
    let request = Request::get("/blog/feed.xml").body(Body::empty()).unwrap();
    let response = site::router().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()["content-type"],
        "application/rss+xml; charset=utf-8"
    );
    let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
    let xml = String::from_utf8(body.to_vec()).unwrap();
    assert!(xml.starts_with(r#"<?xml version="1.0" encoding="UTF-8"?>"#));
    assert!(xml.contains(
        r#"<atom:link href="https://coldforge.app/blog/feed.xml" rel="self" type="application/rss+xml" />"#
    ));
    for post in &site::blog::POSTS {
        let url = post.page().url();
        assert!(xml.contains(&format!("<link>{url}</link>")), "{url}");
        assert!(xml.contains(&format!(r#"<guid isPermaLink="true">{url}</guid>"#)));
    }
    assert!(xml.contains("<pubDate>13 Dec 2026 00:00:00 GMT</pubDate>"));
    assert!(xml.contains("<pubDate>07 Dec 2026 00:00:00 GMT</pubDate>"));
    assert_eq!(xml.matches("<item>").count(), site::blog::POSTS.len());
    assert!(xml.trim_end().ends_with("</rss>"));
}

// Lighthouse findings, kept from coming back: the CSP allows styles and fonts from 'self' only,
// so a third-party font stylesheet is blocked and logs an error; headings must not skip a level;
// an image without a size shifts the page when it loads.
#[tokio::test]
async fn fonts_are_self_hosted_and_preloaded() {
    for (route, _) in PAGES {
        let (_, html) = get(&route.href()).await;
        assert!(!html.contains("fonts.googleapis"), "{route}");
        assert!(!html.contains("fonts.gstatic"), "{route}");
        assert!(
            html.contains(r#"<link rel="preload" href="/fonts/inter-latin.woff2" as="font" type="font/woff2" crossorigin media="(width > 640px)">"#),
            "{route}"
        );
        assert!(
            !html.contains("<h4"),
            "{route}: footer headings follow the page's h2s"
        );
    }
    for font in [
        "/fonts/inter-latin.woff2",
        "/fonts/jetbrains-mono-latin.woff2",
    ] {
        let request = Request::get(font).body(Body::empty()).unwrap();
        let response = site::router().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{font}");
        assert_eq!(response.headers()["content-type"], "font/woff2", "{font}");
    }
    let (_, css) = get("/styles.css").await;
    assert!(css.contains(r#"src: url("/fonts/inter-latin.woff2") format("woff2");"#));
}

/// The first thing on the home page says what Coldforge is; Next.js comes second, as a comparison.
/// The install guide walks four numbered steps, names every `coldforge new` flag, and no longer
/// says markup edits need a recompile (0.0.9 applies them without one).
#[tokio::test]
async fn install_guide_has_four_steps_and_current_facts() {
    let (_, html) = get("/docs").await;
    assert_eq!(html.matches(r#"<section class="step">"#).count(), 4);
    for flag in ["--islands", "--js", "--db sqlite"] {
        assert!(html.contains(&format!("<code>{flag}</code>")), "{flag}");
    }
    assert!(html.contains("markup updated without a rebuild"));
    assert!(!html.contains("without a recompile are the next step"));
}

/// Headings everywhere are mono, so every kind of page preloads the mono font.
#[tokio::test]
async fn every_page_preloads_the_mono_font() {
    let tag = r#"<link rel="preload" href="/fonts/jetbrains-mono-latin.woff2""#;
    for path in [
        "/",
        "/docs",
        "/roadmap",
        "/compare",
        "/blog",
        "/blog/streaming-measured",
    ] {
        assert!(get(path).await.1.contains(tag), "{path}");
    }
}

#[tokio::test]
async fn home_leads_with_coldforge_not_nextjs() {
    let (_, html) = get("/").await;
    let h1 = html.find("<h1>").expect("a heading");
    assert!(html[h1..].starts_with("<h1>Server-rendered web apps in Rust."));
    assert!(!html[h1..html[h1..].find("</h1>").unwrap() + h1].contains("Next.js"));
}
