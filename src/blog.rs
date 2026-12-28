//! The blog: release notes and news, newest first. A post is a `page.rs` under `app/blog/`, a
//! row in [`POSTS`] for its date, and a row in [`crate::seo::PAGES`] for its title and summary.

use std::fmt::Write as _;

use crate::Route;
use crate::seo::{self, SITE};

/// One post.
pub struct Post {
    /// Where it lives.
    pub route: Route,
    /// The day it was published, as `YYYY-MM-DD`.
    pub published: &'static str,
    /// The same day in words, as the page shows it.
    pub date: &'static str,
    /// A word or version for the post's tile on the index, such as `0.0.3`.
    pub tile: &'static str,
}

/// Every post, newest first.
pub const POSTS: [Post; 10] = [
    Post {
        route: Route::BlogColdforge011,
        published: "2026-12-28",
        date: "28 December 2026",
        tile: "0.1.1",
    },
    Post {
        route: Route::BlogColdforge010,
        published: "2026-12-21",
        date: "21 December 2026",
        tile: "0.1.0",
    },
    Post {
        route: Route::BlogColdforge009,
        published: "2026-12-19",
        date: "19 December 2026",
        tile: "0.0.9",
    },
    Post {
        route: Route::BlogColdforge007,
        published: "2026-12-14",
        date: "14 December 2026",
        tile: "0.0.7",
    },
    Post {
        route: Route::BlogStreamingMeasured,
        published: "2026-12-14",
        date: "14 December 2026",
        tile: "Stream",
    },
    Post {
        route: Route::BlogPagesWithoutJavascript,
        published: "2026-12-14",
        date: "14 December 2026",
        tile: "0 KB",
    },
    Post {
        route: Route::BlogColdforge006,
        published: "2026-12-14",
        date: "14 December 2026",
        tile: "0.0.6",
    },
    Post {
        route: Route::BlogColdforge005,
        published: "2026-12-13",
        date: "13 December 2026",
        tile: "0.0.5",
    },
    Post {
        route: Route::BlogColdforge004,
        published: "2026-12-08",
        date: "8 December 2026",
        tile: "0.0.4",
    },
    Post {
        route: Route::BlogColdforge003,
        published: "2026-12-07",
        date: "7 December 2026",
        tile: "0.0.3",
    },
];

impl Post {
    /// The post's row in [`seo::PAGES`], for its title and summary.
    pub fn page(&self) -> &'static seo::Page {
        match seo::page(&self.route.href()) {
            Some(page) => page,
            None => panic!("{} has no row in seo::PAGES", self.route.href()),
        }
    }

    /// The day it was published, as RSS writes dates.
    fn rfc822(&self) -> String {
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let mut parts = self.published.split('-');
        let (Some(year), Some(month), Some(day)) = (parts.next(), parts.next(), parts.next())
        else {
            panic!("{} is not YYYY-MM-DD", self.published);
        };
        let month = month
            .parse::<usize>()
            .ok()
            .and_then(|month| MONTHS.get(month.wrapping_sub(1)))
            .unwrap_or_else(|| panic!("{} has no valid month", self.published));
        format!("{day} {month} {year} 00:00:00 GMT")
    }
}

/// The post at `route`, if it is one.
pub fn post(route: &Route) -> Option<&'static Post> {
    POSTS.iter().find(|post| post.route == *route)
}

/// `/blog/feed.xml`: every post as RSS 2.0, for feed readers.
pub fn feed() -> String {
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <rss version=\"2.0\" xmlns:atom=\"http://www.w3.org/2005/Atom\">\n\
         <channel>\n\
         \x20 <title>Coldforge blog</title>\n\
         \x20 <link>{SITE}{blog}</link>\n\
         \x20 <atom:link href=\"{SITE}{blog}/feed.xml\" rel=\"self\" type=\"application/rss+xml\" />\n\
         \x20 <description>Releases and news from Coldforge, the server-first Rust web framework.</description>\n\
         \x20 <language>en</language>\n",
        blog = Route::Blog.href(),
    );
    if let Some(latest) = POSTS.first() {
        let _ = writeln!(xml, "  <lastBuildDate>{}</lastBuildDate>", latest.rfc822());
    }
    for post in &POSTS {
        let page = post.page();
        let url = page.url();
        let _ = write!(
            xml,
            "  <item>\n\
             \x20   <title>{}</title>\n\
             \x20   <link>{url}</link>\n\
             \x20   <guid isPermaLink=\"true\">{url}</guid>\n\
             \x20   <pubDate>{}</pubDate>\n\
             \x20   <description>{}</description>\n\
             \x20 </item>\n",
            escape(page.heading),
            post.rfc822(),
            escape(page.description),
        );
    }
    xml.push_str("</channel>\n</rss>\n");
    xml
}

/// Text for XML: the five characters that could end or change markup, escaped.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_post_has_a_seo_row_and_a_valid_date() {
        for post in &POSTS {
            assert!(post.page().route.href().starts_with("/blog/"));
            assert_eq!(post.published.len(), 10, "{}", post.published);
            assert!(post.rfc822().ends_with(" GMT"));
        }
    }

    #[test]
    fn posts_are_newest_first() {
        assert!(
            POSTS
                .windows(2)
                .all(|pair| pair[0].published >= pair[1].published)
        );
    }

    #[test]
    fn rss_dates_name_the_month() {
        let date = |route| post(&route).map(Post::rfc822);
        assert_eq!(
            date(Route::BlogColdforge011).as_deref(),
            Some("28 Dec 2026 00:00:00 GMT")
        );
        assert_eq!(
            date(Route::BlogColdforge010).as_deref(),
            Some("21 Dec 2026 00:00:00 GMT")
        );
        assert_eq!(
            date(Route::BlogColdforge007).as_deref(),
            Some("14 Dec 2026 00:00:00 GMT")
        );
        assert_eq!(
            date(Route::BlogColdforge006).as_deref(),
            Some("14 Dec 2026 00:00:00 GMT")
        );
        assert_eq!(
            date(Route::BlogColdforge005).as_deref(),
            Some("13 Dec 2026 00:00:00 GMT")
        );
        assert_eq!(
            date(Route::BlogColdforge004).as_deref(),
            Some("08 Dec 2026 00:00:00 GMT")
        );
        assert_eq!(
            date(Route::BlogColdforge003).as_deref(),
            Some("07 Dec 2026 00:00:00 GMT")
        );
    }

    #[test]
    fn xml_text_is_escaped() {
        assert_eq!(escape(r#"<a & "b">"#), "&lt;a &amp; &quot;b&quot;&gt;");
    }
}
