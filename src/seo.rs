//! Everything search engines and link previews read: one table of pages, and the head tags,
//! structured data, sitemap and llms.txt built from it.
//!
//! A new page gets a row in [`PAGES`] and a card from `cargo run -p og`. The tests in
//! `tests/seo.rs` crawl the site and fail for a page that has neither.

use std::fmt::Write as _;

use coldforge::prelude::*;

use crate::{GITHUB, Route};

/// The site's public origin, without a trailing slash.
pub const SITE: &str = "https://coldforge.app";

/// What the site is, for the home page and structured data.
pub const SUMMARY: &str = "Coldforge is a server-first Rust web framework on Axum: file-based \
    routing, typed links, forms without JavaScript and WebAssembly islands, in one binary.";

include!(concat!(env!("OUT_DIR"), "/last_modified.rs"));

/// One indexable page.
pub struct Page {
    /// Where it lives.
    pub route: Route,
    /// Its visible heading. Shown on its card and in breadcrumbs.
    pub heading: &'static str,
    /// The `<title>`, before " · Coldforge": the heading, or the words people search for.
    pub title: &'static str,
    /// The docs group it sits in. Shown under the heading on its card.
    pub section: &'static str,
    /// What the page says, in one or two sentences, for search results and previews.
    pub description: &'static str,
}

/// Every indexable page, in the order of the docs.
pub const PAGES: [Page; 37] = [
    Page {
        route: Route::Home,
        heading: "Coldforge",
        title: "Coldforge: the Rust framework for server-first web apps",
        section: "Server-first web apps in one Rust binary",
        description: SUMMARY,
    },
    Page {
        route: Route::Docs,
        heading: "Installation",
        title: "Installation and your first project",
        section: "Getting started",
        description: "Install the coldforge command, create a project and run it with live \
            reload. Four steps, from an empty folder to a page that updates when you save.",
    },
    Page {
        route: Route::DocsRouting,
        heading: "Routing",
        title: "File-based routing",
        section: "Building your app",
        description: "Folders and files in app/ define the URLs. A build script turns them \
            into an Axum router and a typed Route enum with one variant per page.",
    },
    Page {
        route: Route::DocsLinks,
        heading: "Faster links",
        title: "Prefetch links before the click, without JavaScript",
        section: "Building your app",
        description: "The browser fetches a link's page before the click, so it opens sooner. \
            On by default, with no script on the page, and careful with sessions and forms.",
    },
    Page {
        route: Route::DocsRouteHandlers,
        heading: "Route handlers",
        title: "Route handlers for APIs, feeds and webhooks",
        section: "Building your app",
        description: "A route.rs answers a URL with plain handler functions instead of a \
            page, with no layout around it. Use it for APIs, health checks, feeds and webhooks.",
    },
    Page {
        route: Route::DocsComponents,
        heading: "Components",
        title: "Components and the view! macro",
        section: "Building your app",
        description: "Write markup with the view! macro and let the Rust compiler check it. \
            Components are plain functions with typed props and children.",
    },
    Page {
        route: Route::DocsIslands,
        heading: "Islands",
        title: "Islands: interactive Rust components in WebAssembly",
        section: "Building your app",
        description: "Islands are components the server renders and the browser brings to \
            life as WebAssembly. They show and repeat parts, wait to load, and call actions.",
    },
    Page {
        route: Route::DocsNpm,
        heading: "npm components",
        title: "npm components: Preact and React parts in a Rust page",
        section: "Building your app",
        description: "Mount a component from npm with <JsIsland>. coldforge build bundles it \
            with esbuild, server renders the first view and reports what each bundle costs.",
    },
    Page {
        route: Route::DocsActions,
        heading: "Actions and forms",
        title: "Server actions and forms without JavaScript",
        section: "Building your app",
        description: "An action is a server function that a form posts to. It works with \
            JavaScript turned off, validates input, takes file uploads and always checks CSRF.",
    },
    Page {
        route: Route::DocsSessions,
        heading: "Sessions",
        title: "Encrypted cookie sessions and flash messages",
        section: "Building your app",
        description: "Keep a little data per visitor across requests, such as who signed in or \
            a message for the next page, in an encrypted cookie the visitor cannot read.",
    },
    Page {
        route: Route::DocsAccounts,
        heading: "Accounts and guards",
        title: "User accounts in Rust: sign up, sign in, reset a password",
        section: "Building your app",
        description: "One command writes sign-up, email confirmation, sign-in and password reset into your \
            app, and a guard.rs file keeps a whole folder of pages private.",
    },
    Page {
        route: Route::DocsJobs,
        heading: "Jobs and email",
        title: "Background jobs and email in Rust, without another server",
        section: "Building your app",
        description: "Run slow work after the page has answered, in SQLite or PostgreSQL: retried when it \
            fails, on a schedule when you want, with emails written in view!.",
    },
    Page {
        route: Route::DocsStreaming,
        heading: "Streaming and caching",
        title: "Streaming with Await and loading.rs, and caching pages",
        section: "Building your app",
        description: "Stream slow parts with <Await>, show a loading.rs while a page renders, \
            keep pages and data in memory or Redis, and export the site as a folder of HTML.",
    },
    Page {
        route: Route::DocsLive,
        heading: "Live pages",
        title: "Live updates from the server, without WebAssembly",
        section: "Building your app",
        description: "Wrap a list in <Live> and every open page updates when the data changes. Each visitor \
            gets their own version, and you write no code for the browser.",
    },
    Page {
        route: Route::DocsTesting,
        heading: "Testing",
        title: "Testing pages, actions and handlers",
        section: "Building your app",
        description: "The generated router() is a normal Axum router, so tests send it \
            requests directly. No server, no port and no browser.",
    },
    Page {
        route: Route::DocsConfiguration,
        heading: "Configuration",
        title: "Configuration and environment variables",
        section: "Going to production",
        description: "Settings come from coldforge.toml and the environment: address, secret, \
            production mode, limits and Tailwind. A database goes in application state.",
    },
    Page {
        route: Route::DocsDeploying,
        heading: "Deploying",
        title: "Deploying a single binary",
        section: "Going to production",
        description: "A Coldforge app builds into one executable with its pages, styles and \
            public files inside. Run it in a container behind HTTPS, with liveness checks.",
    },
    Page {
        route: Route::DocsEncryption,
        heading: "Post-quantum HTTPS",
        title: "Post-quantum HTTPS with X25519MLKEM768",
        section: "Going to production",
        description: "Serve HTTPS with hybrid post-quantum key exchange (ML-KEM and X25519, \
            RFC 10024), behind a proxy or directly with the tls feature, and check it with OpenSSL.",
    },
    Page {
        route: Route::DocsCli,
        heading: "CLI",
        title: "The coldforge CLI",
        section: "Reference",
        description: "The coldforge command creates, runs and builds projects: new, dev with \
            live reload, build, start and routes.",
    },
    Page {
        route: Route::Compare,
        heading: "Rust web frameworks compared",
        title: "Best Rust web framework in 2026: 8 compared by use case",
        section: "Compare",
        description: "Axum, Actix Web, Rocket, Loco, Leptos, Dioxus, Topcoat and Coldforge: \
            what each Rust web framework is for, and which one fits your project.",
    },
    Page {
        route: Route::CompareAxum,
        heading: "Coldforge vs Axum",
        title: "Coldforge vs Axum: when to add a framework to Axum",
        section: "Compare",
        description: "Coldforge is built on Axum. What it adds for web pages (folder routes, \
            typed links, forms, CSRF), what stays the same, and when plain Axum is enough.",
    },
    Page {
        route: Route::CompareLeptos,
        heading: "Coldforge vs Leptos",
        title: "Coldforge vs Leptos: plain HTML or a reactive Rust app",
        section: "Compare",
        description: "Leptos runs your app in the browser as WebAssembly. Coldforge sends HTML \
            and adds islands. How they differ, and which one fits your project.",
    },
    Page {
        route: Route::CompareNextjs,
        heading: "Coldforge vs Next.js",
        title: "Next.js in Rust: how Coldforge compares",
        section: "Compare",
        description: "Looking for a Next.js alternative in Rust? Coldforge has app folders, \
            layouts and server actions in one binary, without Node. What you gain and give up.",
    },
    Page {
        route: Route::CompareAxumVsActixWeb,
        heading: "Axum vs Actix Web",
        title: "Axum vs Actix Web (2026): choosing a Rust web framework",
        section: "Compare",
        description: "Axum and Actix Web side by side: routing, Tower or Actix middleware,             state, WebSockets, HTTPS and testing, with the same handler in both.",
    },
    Page {
        route: Route::CompareLeptosVsDioxus,
        heading: "Leptos vs Dioxus",
        title: "Leptos vs Dioxus (2026): choosing a Rust UI framework",
        section: "Compare",
        description: "Leptos and Dioxus compared: signals or a virtual DOM, web only or             desktop and mobile too, server rendering, tooling and the same counter in both.",
    },
    Page {
        route: Route::Roadmap,
        heading: "Roadmap",
        title: "Roadmap",
        section: "Project",
        description: "Coldforge is built in milestones, each with a clear \"done when\". See \
            what is done, what is being built now and what comes next.",
    },
    Page {
        route: Route::Blog,
        heading: "Blog",
        title: "Blog: Coldforge releases and news",
        section: "Project",
        description: "Release notes and news from Coldforge, the server-first Rust web \
            framework: what each version adds, with code, and how to upgrade.",
    },
    Page {
        route: Route::BlogColdforge011,
        heading: "Coldforge 0.1.1: accounts in one command",
        title: "Coldforge 0.1.1: accounts, live pages, jobs and email in Rust",
        section: "Release",
        description: "coldforge new --auth writes sign-up, sign-in and password reset into your app. Also: \
            live pages, background jobs, email, form rules and faster links.",
    },
    Page {
        route: Route::BlogColdforge010,
        heading: "Coldforge 0.1.0: an API you can build on",
        title: "Coldforge 0.1.0: a Rust web framework with a stable API",
        section: "Release",
        description: "From 0.1.0 on, updates within 0.1 keep your app working. Also: 13 fixes for \
            npm components and static export, and static pages listed from your database.",
    },
    Page {
        route: Route::BlogColdforge009,
        heading: "Coldforge 0.0.9: npm components, markup hot reload and Redis",
        title: "Coldforge 0.0.9: npm components, HTML hot reload, Redis and export",
        section: "Release",
        description: "Mount Preact or React components from npm with <JsIsland>, see HTML edits \
            in 160 ms without a rebuild, export the site as HTML, and share one cache via Redis.",
    },
    Page {
        route: Route::BlogColdforge007,
        heading: "Coldforge 0.0.7: loading.rs and static pages",
        title: "Coldforge 0.0.7: loading.rs, and static pages built at start",
        section: "Release",
        description: "A loading.rs shows while a slow page renders, and the page follows in \
            the same response. Static pages are rendered at start and kept until a tag drops them.",
    },
    Page {
        route: Route::BlogStreamingMeasured,
        heading: "Streaming HTML in Rust, measured",
        title: "Streaming HTML in Rust, measured: 2.23 s to 0.10 s",
        section: "Measured",
        description: "A blog page with a slow comments API, three ways: blocking (2.23 s to first \
            paint), streamed with <Await> (0.10 s) and cached (0.08 s).",
    },
    Page {
        route: Route::BlogPagesWithoutJavascript,
        heading: "Rust pages with no JavaScript, measured against Next.js",
        title: "Rust pages with no JavaScript vs Next.js, measured",
        section: "Measured",
        description: "The same text page sends 449.6 KB of JavaScript in Next.js and none in \
            Coldforge. With one button, the Coldforge button works 370 ms sooner on a slow phone.",
    },
    Page {
        route: Route::BlogColdforge006,
        heading: "Coldforge 0.0.6: streaming, caching and 26 fixes",
        title: "Coldforge 0.0.6: streaming with Await, page and data caching, 26 fixes",
        section: "Release",
        description: "Pages are sent at once and slow parts stream in with <Await>. Pages and \
            data can be kept in memory and refreshed by tag, and all 26 open issues are fixed.",
    },
    Page {
        route: Route::BlogColdforge005,
        heading: "Coldforge 0.0.5: island lists, SQLite and a security audit",
        title: "Coldforge 0.0.5: lists in islands, SQLite, Tailwind, security fixes",
        section: "Release",
        description: "Islands show, hide and repeat parts of a page. New projects can start with \
            islands or SQLite, Tailwind needs no Node, and an audit brought nine security fixes.",
    },
    Page {
        route: Route::BlogColdforge004,
        heading: "Coldforge 0.0.4: current dependencies, and answers that arrive",
        title: "Coldforge 0.0.4: latest dependencies, Rust 1.91 and a lingering close",
        section: "Release",
        description: "Every dependency on its latest release, Rust 1.91 as the minimum, and \
            answers sent before a request was fully read no longer lost to a TCP reset.",
    },
    Page {
        route: Route::BlogColdforge003,
        heading: "Coldforge 0.0.3: Rust islands call server actions",
        title: "Coldforge 0.0.3: lazy hydration and server actions for Rust islands",
        section: "Release",
        description: "Rust WebAssembly islands now hydrate on visible, idle or interaction, and \
            call server actions with typed input. The same form still works without JavaScript.",
    },
];

impl Page {
    /// The full `<title>`: the site name is added unless the title already starts with it.
    pub fn document_title(&self) -> String {
        if self.title.starts_with("Coldforge") {
            self.title.to_owned()
        } else {
            format!("{} · Coldforge", self.title)
        }
    }

    /// The absolute URL search engines should index.
    pub fn url(&self) -> String {
        format!("{SITE}{}", self.route.href())
    }

    /// The card's file name in `public/og/`, without `.png`: `home`, `docs`, `docs-routing`.
    pub fn card(&self) -> String {
        match self.route.href().trim_matches('/') {
            "" => "home".to_owned(),
            path => path.replace('/', "-"),
        }
    }

    /// The absolute URL of the card.
    pub fn card_url(&self) -> String {
        format!("{SITE}/og/{}.png", self.card())
    }

    /// Alt text for the card.
    pub fn card_alt(&self) -> String {
        if self.route == Route::Home {
            format!("Coldforge. {}", self.section)
        } else if self.is_blog() {
            format!("{}, on the Coldforge blog", self.heading)
        } else if self.is_comparison() {
            format!("{}, on the Coldforge site", self.heading)
        } else {
            format!("{}, in the Coldforge docs: {}", self.heading, self.section)
        }
    }

    /// The source file whose last commit dates the page.
    pub fn source(&self) -> String {
        match self.route.href().trim_matches('/') {
            "" => "app/page.rs".to_owned(),
            path => format!("app/{path}/page.rs"),
        }
    }

    /// The day the page's file last changed in git, when the build could tell.
    pub fn last_modified(&self) -> Option<&'static str> {
        let source = self.source();
        LAST_MODIFIED
            .iter()
            .find(|(file, _)| *file == source)
            .map(|(_, date)| *date)
    }

    fn is_doc(&self) -> bool {
        self.route.href().starts_with("/docs")
    }

    /// The blog's index or one of its posts.
    pub fn is_blog(&self) -> bool {
        self.route.href().starts_with("/blog")
    }

    /// The comparisons' hub or one of its pages.
    pub fn is_comparison(&self) -> bool {
        self.route.href().starts_with("/compare")
    }

    /// The post this page is, if it is one.
    pub fn post(&self) -> Option<&'static crate::blog::Post> {
        crate::blog::post(&self.route)
    }
}

/// The page at `path`, if it is one of [`PAGES`].
pub fn page(path: &str) -> Option<&'static Page> {
    let path = match path.trim_end_matches('/') {
        "" => "/",
        path => path,
    };
    PAGES.iter().find(|page| page.route.href() == path)
}

/// Head tags for the page at `path`: title, description, canonical URL, Open Graph and X cards.
pub fn metadata(path: &str) -> Metadata {
    let Some(page) = page(path) else {
        return base();
    };
    let url = page.url();
    let image = page.card_url();
    let alt = page.card_alt();
    let social_title = if page.route == Route::Home {
        page.title.to_owned()
    } else {
        format!("{} · Coldforge", page.heading)
    };
    base()
        .title(page.document_title())
        .description(page.description)
        .canonical(url.clone())
        .open_graph(
            "type",
            if page.is_doc() || page.post().is_some() {
                "article"
            } else {
                "website"
            },
        )
        .open_graph("title", social_title.clone())
        .open_graph("description", page.description)
        .open_graph("url", url)
        .open_graph("image", image.clone())
        .open_graph("image:type", "image/png")
        .open_graph("image:width", "1200")
        .open_graph("image:height", "630")
        .open_graph("image:alt", alt.clone())
        .meta("twitter:card", "summary_large_image")
        .meta("twitter:title", social_title)
        .meta("twitter:description", page.description)
        .meta("twitter:image", image)
        .meta("twitter:image:alt", alt)
}

/// The tags every page shares, and all a page outside [`PAGES`] gets: no canonical URL, card or
/// description to claim it is another page.
pub fn base() -> Metadata {
    Metadata::new()
        .title("Coldforge")
        .meta(
            "robots",
            "index, follow, max-image-preview:large, max-snippet:-1",
        )
        .open_graph("site_name", "Coldforge")
        .open_graph("locale", "en_US")
}

/// Schema.org structured data for the page at `path`, as one `@graph`: the site, the software,
/// the page itself and its breadcrumbs. Only what the page visibly says.
pub fn json_ld(path: &str) -> Option<Html> {
    let page = page(path)?;
    let url = page.url();
    let mut graph = vec![
        format!(
            r#"{{"@type":"WebSite","@id":"{SITE}/#website","url":"{SITE}/","name":"Coldforge","description":{},"inLanguage":"en"}}"#,
            json(SUMMARY)
        ),
        format!(
            r#"{{"@type":"SoftwareSourceCode","@id":"{SITE}/#software","name":"Coldforge","description":{},"url":"{SITE}/","codeRepository":"{GITHUB}","programmingLanguage":{{"@type":"ComputerLanguage","name":"Rust"}},"license":["https://spdx.org/licenses/MIT.html","https://spdx.org/licenses/Apache-2.0.html"],"sameAs":["{GITHUB}","https://crates.io/crates/coldforge","https://docs.rs/coldforge"]}}"#,
            json(SUMMARY)
        ),
    ];

    let post = page.post();
    let page_type = if page.is_doc() {
        "TechArticle"
    } else if post.is_some() {
        "BlogPosting"
    } else if page.route == Route::Blog {
        "Blog"
    } else {
        "WebPage"
    };
    let mut node = format!(
        r#"{{"@type":"{page_type}","@id":"{url}#page","url":"{url}","name":{},"headline":{},"description":{},"image":"{}","inLanguage":"en","isPartOf":{{"@id":"{SITE}/#website"}},"about":{{"@id":"{SITE}/#software"}}"#,
        json(&page.document_title()),
        json(page.heading),
        json(page.description),
        page.card_url(),
    );
    if let Some(post) = post {
        let _ = write!(
            node,
            r#","datePublished":"{published}","author":{{"@type":"Organization","name":"Coldforge","url":"{SITE}/"}},"publisher":{{"@type":"Organization","name":"Coldforge","url":"{SITE}/","logo":{{"@type":"ImageObject","url":"{SITE}/apple-touch-icon.png"}}}},"mainEntityOfPage":"{url}""#,
            published = post.published,
        );
    }
    if let Some(date) = page.last_modified().or(post.map(|post| post.published)) {
        let _ = write!(node, r#","dateModified":"{date}""#);
    }
    if page.route != Route::Home {
        let _ = write!(node, r#","breadcrumb":{{"@id":"{url}#breadcrumb"}}"#);
    }
    node.push('}');
    graph.push(node);

    if page.route != Route::Home {
        let mut trail = vec![("Home", format!("{SITE}/"))];
        if page.is_doc() && page.route != Route::Docs {
            trail.push(("Docs", format!("{SITE}{}", Route::Docs.href())));
        }
        if page.is_comparison() && page.route != Route::Compare {
            trail.push(("Compare", format!("{SITE}{}", Route::Compare.href())));
        }
        if page.post().is_some() {
            trail.push(("Blog", format!("{SITE}{}", Route::Blog.href())));
        }
        trail.push((
            if page.route == Route::Docs {
                "Docs"
            } else {
                page.heading
            },
            url.clone(),
        ));
        let items = trail
            .iter()
            .enumerate()
            .map(|(index, (name, item))| {
                format!(
                    r#"{{"@type":"ListItem","position":{},"name":{},"item":"{item}"}}"#,
                    index + 1,
                    json(name)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        graph.push(format!(
            r#"{{"@type":"BreadcrumbList","@id":"{url}#breadcrumb","itemListElement":[{items}]}}"#
        ));
    }

    Some(Html::trusted(format!(
        r#"<script type="application/ld+json">{{"@context":"https://schema.org","@graph":[{}]}}</script>"#,
        graph.join(",")
    )))
}

/// `sitemap.xml`: every page, with the day its file last changed when known.
pub fn sitemap() -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for page in &PAGES {
        let _ = write!(xml, "  <url>\n    <loc>{}</loc>\n", page.url());
        if let Some(date) = page.last_modified() {
            let _ = writeln!(xml, "    <lastmod>{date}</lastmod>");
        }
        xml.push_str("  </url>\n");
    }
    xml.push_str("</urlset>\n");
    xml
}

/// `llms.txt`: what the site is and where each topic is documented, for AI assistants.
pub fn llms_txt() -> String {
    let mut text = format!(
        "# Coldforge\n\n> {SUMMARY}\n\n\
         Coldforge 0.1 is young; releases within 0.1 do not break apps. The source is at {GITHUB}, \
         the crate at https://crates.io/crates/coldforge and the API reference at \
         https://docs.rs/coldforge.\n\n\
         Good fit: server-rendered sites and form-driven apps in Rust, deployed as one binary, \
         that should work without JavaScript. Poor fit: JSON-only APIs (plain Axum is enough), \
         highly interactive browser apps (Leptos or Dioxus) and teams that need a framework \
         with years in production.\n"
    );
    let mut section = "";
    for page in PAGES.iter().filter(|page| page.route != Route::Home) {
        if page.section != section {
            section = page.section;
            let _ = write!(text, "\n## {section}\n\n");
        }
        let _ = writeln!(
            text,
            "- [{}]({}): {}",
            page.heading,
            page.url(),
            page.description
        );
    }
    text
}

/// A JSON string literal. `<` is escaped so text can never close the surrounding script tag.
fn json(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '<' => out.push_str("\\u003c"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_strings_cannot_end_the_script() {
        assert_eq!(
            json("a\"b\\c</script>\n"),
            r#""a\"b\\c\u003c/script>\u000a""#
        );
    }

    #[test]
    fn cards_are_named_after_paths() {
        let names: Vec<_> = PAGES.iter().map(Page::card).collect();
        assert!(names.contains(&"home".to_owned()));
        assert!(names.contains(&"docs-route-handlers".to_owned()));
    }
}
