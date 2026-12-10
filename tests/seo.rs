//! What search engines and link previews read is complete, consistent and matches the pages.

#![allow(clippy::unwrap_used, clippy::expect_used)] // Integration tests: panics are failures.

use std::collections::{BTreeSet, HashSet, VecDeque};

use coldforge::axum::body::{Body, to_bytes};
use coldforge::axum::http::{Request, StatusCode, header};
use site::seo::{PAGES, SITE};
use tower::ServiceExt;

struct Response {
    status: StatusCode,
    content_type: String,
    body: Vec<u8>,
}

impl Response {
    fn text(&self) -> String {
        String::from_utf8(self.body.clone()).unwrap()
    }
}

async fn get(path: &str) -> Response {
    let request = Request::get(path).body(Body::empty()).unwrap();
    let response = site::router().oneshot(request).await.unwrap();
    let status = response.status();
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .map(|value| value.to_str().unwrap().to_owned())
        .unwrap_or_default();
    let body = to_bytes(response.into_body(), 1 << 22)
        .await
        .unwrap()
        .to_vec();
    Response {
        status,
        content_type,
        body,
    }
}

fn unescape(text: &str) -> String {
    text.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// The value of the first `attribute="..."` that follows `anchor` in `html`.
fn value_after(html: &str, anchor: &str, attribute: &str) -> Option<String> {
    let (_, rest) = html.split_once(anchor)?;
    let tag = rest.split_once('>')?.0;
    let (_, value) = tag.split_once(&format!("{attribute}=\""))?;
    Some(unescape(value.split_once('"')?.0))
}

fn meta(html: &str, name: &str) -> Option<String> {
    value_after(html, &format!("<meta name=\"{name}\""), "content")
}

fn og(html: &str, property: &str) -> Option<String> {
    value_after(
        html,
        &format!("<meta property=\"og:{property}\""),
        "content",
    )
}

/// Every HTML page reachable by following links from the home page.
async fn crawl() -> BTreeSet<String> {
    let mut seen = BTreeSet::from(["/".to_owned()]);
    let mut queue = VecDeque::from(["/".to_owned()]);
    while let Some(path) = queue.pop_front() {
        let response = get(&path).await;
        assert_eq!(
            response.status,
            StatusCode::OK,
            "{path} is linked but fails"
        );
        for link in response.text().split("href=\"").skip(1) {
            let link = link.split('"').next().unwrap();
            let link = link.split(['#', '?']).next().unwrap();
            let file = link.rsplit('/').next().unwrap();
            if !link.starts_with('/') || link.starts_with("//") || file.contains('.') {
                continue;
            }
            if seen.insert(link.to_owned()) {
                queue.push_back(link.to_owned());
            }
        }
    }
    seen
}

#[tokio::test]
async fn every_linked_page_is_in_the_seo_table() {
    let linked = crawl().await;
    let listed: BTreeSet<String> = PAGES.iter().map(|page| page.route.href()).collect();
    assert_eq!(
        linked, listed,
        "add new pages to site::seo::PAGES and run `cargo run -p og`"
    );
}

/// `html` without what repeats on every page: header, footer, docs menus, pager, table of contents.
fn body_text(html: &str) -> String {
    let mut html = html.to_owned();
    for (open, close) in [
        ("<header", "</header>"),
        ("<footer", "</footer>"),
        (r#"<nav class="sidebar""#, "</nav>"),
        (r#"<nav class="pager""#, "</nav>"),
        (r#"<details class="docs-menu""#, "</details>"),
        (r#"<aside class="toc""#, "</aside>"),
    ] {
        while let Some(start) = html.find(open) {
            let end = start + html[start..].find(close).unwrap() + close.len();
            html.replace_range(start..end, "");
        }
    }
    html
}

/// Search engines and readers find a page through the sentences that link to it, and learn what
/// it is about from the words of those links. Menus do not count: they say the same everywhere.
#[tokio::test]
async fn every_guide_is_linked_from_the_text_of_three_pages_in_different_words() {
    let mut links: Vec<(String, String, String)> = Vec::new(); // from, to, words
    for page in &PAGES {
        let from = page.route.href();
        let html = body_text(&get(&from).await.text());
        for anchor in html.split("<a ").skip(1) {
            let (tag, rest) = anchor.split_once('>').unwrap();
            let Some(target) = value_after(&format!("<a {tag}>"), "<a ", "href") else {
                continue;
            };
            let to = target.split('#').next().unwrap().to_owned();
            let words = rest.split_once("</a>").unwrap().0.to_owned();
            if to != from {
                links.push((from.clone(), to, words));
            }
        }
    }
    for page in &PAGES {
        let path = page.route.href();
        if path == "/" || page.is_blog() {
            continue;
        }
        let to_page = || links.iter().filter(|(_, to, _)| *to == path);
        let from: BTreeSet<_> = to_page().map(|(from, _, _)| from).collect();
        let words: BTreeSet<_> = to_page().map(|(_, _, words)| words).collect();
        assert!(from.len() >= 3, "{path} is linked only from {from:?}");
        assert!(words.len() >= 3, "{path} is always called {words:?}");
    }
}

#[tokio::test]
async fn every_page_has_complete_and_unique_tags() {
    let mut titles = HashSet::new();
    let mut descriptions = HashSet::new();
    for page in &PAGES {
        let path = page.route.href();
        let html = get(&path).await.text();

        let title = html
            .split_once("<title>")
            .and_then(|(_, rest)| rest.split_once("</title>"))
            .map(|(title, _)| unescape(title))
            .expect("a title");
        assert_eq!(title, page.document_title(), "{path}");
        assert!(
            titles.insert(title.clone()),
            "{path}: duplicate title {title}"
        );
        assert!(
            title.chars().count() <= 70,
            "{path}: title too long: {title}"
        );

        let description = meta(&html, "description").expect("a description");
        assert_eq!(description, page.description, "{path}");
        let length = description.chars().count();
        assert!(
            (70..=160).contains(&length),
            "{path}: description is {length} characters"
        );
        assert!(
            descriptions.insert(description),
            "{path}: duplicate description"
        );

        let canonical = value_after(&html, "<link rel=\"canonical\"", "href");
        assert_eq!(canonical.as_deref(), Some(page.url().as_str()), "{path}");
        assert_eq!(og(&html, "url"), Some(page.url()), "{path}");
        assert_eq!(og(&html, "image"), Some(page.card_url()), "{path}");
        assert_eq!(og(&html, "image:width").as_deref(), Some("1200"), "{path}");
        assert_eq!(og(&html, "image:height").as_deref(), Some("630"), "{path}");
        assert!(
            og(&html, "image:alt").is_some_and(|alt| !alt.is_empty()),
            "{path}"
        );
        assert!(og(&html, "title").is_some(), "{path}");
        assert_eq!(og(&html, "description").as_deref(), Some(page.description));
        assert_eq!(
            meta(&html, "twitter:card").as_deref(),
            Some("summary_large_image"),
            "{path}"
        );
        assert_eq!(
            meta(&html, "twitter:image"),
            Some(page.card_url()),
            "{path}"
        );
        assert!(
            meta(&html, "robots").is_some_and(|robots| robots.starts_with("index, follow")),
            "{path}"
        );
    }
}

#[tokio::test]
async fn every_card_is_a_1200_by_630_png() {
    for page in &PAGES {
        let path = page.card_url().strip_prefix(SITE).unwrap().to_owned();
        let response = get(&path).await;
        assert_eq!(
            response.status,
            StatusCode::OK,
            "{path} is missing: run `cargo run -p og`"
        );
        assert_eq!(response.content_type, "image/png", "{path}");
        let png = &response.body;
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "{path}");
        let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
        let height = u32::from_be_bytes(png[20..24].try_into().unwrap());
        assert_eq!((width, height), (1200, 630), "{path}");
        assert!(png.len() < 300_000, "{path} is {} bytes", png.len());
    }
}

#[tokio::test]
async fn structured_data_is_valid_json_about_the_page() {
    for page in &PAGES {
        let path = page.route.href();
        let html = get(&path).await.text();
        let opening = r#"<script type="application/ld+json">"#;
        assert_eq!(
            html.matches("<script").count(),
            1,
            "{path}: one script, the data"
        );
        let json = html
            .split_once(opening)
            .and_then(|(_, rest)| rest.split_once("</script>"))
            .map(|(json, _)| json)
            .expect("structured data");
        let data: serde_json::Value = serde_json::from_str(json).unwrap();
        let graph = data["@graph"].as_array().unwrap();
        let types: Vec<&str> = graph
            .iter()
            .map(|node| node["@type"].as_str().unwrap())
            .collect();
        assert!(types.contains(&"WebSite"), "{path}: {types:?}");
        assert!(types.contains(&"SoftwareSourceCode"), "{path}: {types:?}");
        let node = graph
            .iter()
            .find(|node| node["@id"] == format!("{}#page", page.url()))
            .expect("a node for the page");
        assert_eq!(node["description"], page.description, "{path}");
        assert_eq!(node["image"], page.card_url(), "{path}");
        if let Some(post) = page.post() {
            assert_eq!(node["@type"], "BlogPosting", "{path}");
            assert_eq!(node["datePublished"], post.published, "{path}");
            assert!(node["dateModified"].is_string(), "{path}");
            assert_eq!(node["author"]["name"], "Coldforge", "{path}");
            assert_eq!(node["headline"], page.heading, "{path}");
        }

        let crumbs = graph.iter().find(|node| node["@type"] == "BreadcrumbList");
        if path == "/" {
            assert!(crumbs.is_none());
        } else {
            let items = crumbs.expect("breadcrumbs")["itemListElement"]
                .as_array()
                .unwrap();
            assert_eq!(items.first().unwrap()["item"], format!("{SITE}/"), "{path}");
            assert_eq!(items.last().unwrap()["item"], page.url(), "{path}");
            if page.post().is_some() {
                assert_eq!(items[1]["item"], format!("{SITE}/blog"), "{path}");
            }
        }
    }
}

#[tokio::test]
async fn sitemap_lists_exactly_the_pages() {
    let response = get("/sitemap.xml").await;
    assert_eq!(response.status, StatusCode::OK);
    assert!(response.content_type.starts_with("application/xml"));
    let xml = response.text();
    assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
    let locations: BTreeSet<String> = xml
        .split("<loc>")
        .skip(1)
        .map(|rest| rest.split_once("</loc>").unwrap().0.to_owned())
        .collect();
    let expected: BTreeSet<String> = PAGES.iter().map(|page| page.url()).collect();
    assert_eq!(locations, expected);
    for date in xml.split("<lastmod>").skip(1) {
        let date = date.split_once("</lastmod>").unwrap().0;
        assert!(
            date.len() == 10 && date.as_bytes()[4] == b'-',
            "lastmod {date}"
        );
    }
}

#[tokio::test]
async fn robots_allows_everyone_and_names_the_sitemap() {
    let response = get("/robots.txt").await;
    assert_eq!(response.status, StatusCode::OK);
    let text = response.text();
    assert!(!text.contains("Disallow: /"), "{text}");
    assert!(
        text.contains(&format!("Sitemap: {SITE}/sitemap.xml")),
        "{text}"
    );
}

#[tokio::test]
async fn llms_txt_links_every_page() {
    let response = get("/llms.txt").await;
    assert_eq!(response.status, StatusCode::OK);
    assert!(response.content_type.starts_with("text/plain"));
    let text = response.text();
    assert!(text.starts_with("# Coldforge\n"));
    for page in PAGES.iter().skip(1) {
        assert!(
            text.contains(&format!("]({})", page.url())),
            "{}",
            page.url()
        );
    }
}

#[tokio::test]
async fn icons_are_served() {
    for (path, kind) in [
        ("/favicon.ico", "image/x-icon"),
        ("/favicon.svg", "image/svg+xml"),
        ("/apple-touch-icon.png", "image/png"),
    ] {
        let response = get(path).await;
        assert_eq!(response.status, StatusCode::OK, "{path}");
        assert_eq!(response.content_type, kind, "{path}");
    }
}
