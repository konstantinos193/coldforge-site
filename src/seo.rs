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
pub const PAGES: [Page; 14] = [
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
            reload. Coldforge is pre-alpha, so expect the API to change between releases.",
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
            life as WebAssembly. They can wait to load, and call server actions with typed input.",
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
        description: "Coldforge reads three environment variables: HOST, PORT and \
            COLDFORGE_SECRET. Everything else is your own code, passed in as application state.",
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
        route: Route::Roadmap,
        heading: "Roadmap",
        title: "Roadmap",
        section: "Project",
        description: "Coldforge is built in milestones, each with a clear \"done when\". See \
            what is done, what is being built now and what comes next.",
    },
];

impl Page {
    /// The full `<title>`.
    pub fn document_title(&self) -> String {
        if self.route == Route::Home {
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
        .open_graph("type", if page.is_doc() { "article" } else { "website" })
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

    let page_type = if page.is_doc() {
        "TechArticle"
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
    if let Some(date) = page.last_modified() {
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
         Coldforge is pre-alpha: the API changes between releases. The source is at {GITHUB}, \
         the crate at https://crates.io/crates/coldforge and the API reference at \
         https://docs.rs/coldforge.\n"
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
