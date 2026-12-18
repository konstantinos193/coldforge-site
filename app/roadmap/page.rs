//! The roadmap, for people who use Coldforge or are deciding whether to: what works today, what
//! is being built and what comes next, in plain words. The full checklist is ROADMAP.md.

use coldforge::prelude::*;

use crate::{GITHUB, Route};

/// When this page last matched ROADMAP.md on `main`.
const UPDATED: &str = "19 December 2026";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Done,
    InProgress,
    Planned,
}

impl Status {
    fn class(self) -> &'static str {
        match self {
            Self::Done => "milestone done",
            Self::InProgress => "milestone active",
            Self::Planned => "milestone",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Done => "Done",
            Self::InProgress => "In progress",
            Self::Planned => "Planned",
        }
    }
}

struct Milestone {
    id: &'static str,
    name: &'static str,
    status: Status,
    /// What it means for someone building an app, in one or two sentences.
    summary: &'static str,
    done: &'static [&'static str],
    left: &'static [&'static str],
}

const MILESTONES: [Milestone; 9] = [
    Milestone {
        id: "M0",
        name: "Foundations",
        status: Status::Done,
        summary: "The ground rules: one repository, tests on Linux, Windows and macOS for every \
            change, and the way HTML is written inside Rust.",
        done: &[
            "Tests, formatting and lint checks run on Linux, Windows and macOS for every change.",
            "Works with Rust 1.100 and newer.",
            "HTML is written with a view! macro that looks like JSX.",
            "Licensed MIT or Apache-2.0, at your option.",
        ],
        left: &[],
    },
    Milestone {
        id: "M1",
        name: "Pages and routing",
        status: Status::Done,
        summary: "Folders in app/ become URLs, layouts wrap pages, and links are checked by the \
            compiler: a typo in a link fails the build instead of reaching your visitors.",
        done: &[
            "Static, dynamic ([id]) and catch-all URLs, route groups and private folders.",
            "Nested layouts. A page and all its layouts load at the same time, not one after another.",
            "Typed links: Route::RoomsId { id: 7 } instead of a string.",
            "Page titles, descriptions and social preview tags, set per page.",
            "Files from public/, with compression and browser caching.",
            "Middleware that runs before every request.",
        ],
        left: &[],
    },
    Milestone {
        id: "M2",
        name: "Forms and actions",
        status: Status::Done,
        summary: "Forms post to plain Rust functions and work with JavaScript turned off. \
            Protection against forged requests is always on. Bad input shows the form again \
            with messages and what the visitor typed.",
        done: &[
            "#[action] functions with typed input.",
            "Forgery (CSRF) protection on every form, with no switch to turn it off.",
            "Field errors and the visitor's input kept when a form is sent back.",
            "Typed redirects after a form, which cannot send visitors to another site by accident.",
            "Clear compiler messages for a form action written as a string, and for an action outside app/.",
            "The upload limit is yours to set, in coldforge.toml or the environment.",
        ],
        left: &[],
    },
    Milestone {
        id: "M3",
        name: "Islands",
        status: Status::InProgress,
        summary: "Small interactive parts of a page, like a counter or a form, that run in the \
            browser while the rest of the page stays plain HTML. Islands work today: they can \
            wait to load, call server actions, and show, hide and repeat parts of the page.",
        done: &[
            "Signals: values that update the page when they change.",
            "#[island] components, rendered on the server and brought to life in the browser \
             without rendering again.",
            "Only pages with an island load its script.",
            "coldforge dev rebuilds islands and reloads the page when you save.",
            "Load each island when it scrolls into view, when the browser is idle, or on first use.",
            "Call a server action from an island, with the types checked by the compiler. The \
             same form still works with JavaScript off.",
            "Parts of an island that show, hide and repeat: views from closures, and lists kept \
             in step by key, so a row that moves keeps its state.",
            "Any form is sent without a page load when an island's script is on the page, with no \
             island code.",
            "coldforge new --islands starts a project with islands set up.",
            "A smaller download: the example's islands went from 58.8 KB to 49.9 KB compressed, \
             lists included, against a 60 KB budget.",
            "JavaScript from an island, inline or from a file.",
            "A form sent without a page load brings the next page's stylesheets and head tags.",
        ],
        left: &[
            "Smaller still: panic messages and the allocator are most of what is left to cut.",
            "A way to opt one form out of being sent without a page load.",
        ],
    },
    Milestone {
        id: "M4",
        name: "Dev loop",
        status: Status::Done,
        summary: "The coldforge command: start a project, run it, and see your changes in the \
            browser as you save.",
        done: &[
            "coldforge new, dev, build and start.",
            "The browser reloads after each save. Compile errors show over the page.",
            "A failed build keeps the last working version running.",
            "A badge on the page shows when a build runs, how long it took, and its errors.",
            "Edits to HTML inside view! show without recompiling.",
            "Measured on Linux: an HTML edit visible 160 ms after the save, a code edit in 1.6 s.",
        ],
        left: &[],
    },
    Milestone {
        id: "M5",
        name: "Errors and streaming",
        status: Status::Done,
        summary: "Friendly error and not-found pages, then pages that show what is ready first \
            and fill in slow parts as they arrive.",
        done: &[
            "error.rs and not_found.rs pages, each for its folder and everything below it.",
            "A server error never shows its cause to visitors.",
            "coldforge routes lists these pages and the URLs each one covers.",
            "Streaming with <Await>: the page is sent at once, and slow parts follow in the \
             same response as they finish.",
            "loading.rs: a folder's loading view inside its layouts while its page renders.",
            "Slow parts written in place, in document order, for readers without JavaScript.",
            "A not-found page sees the address that was asked for.",
        ],
        left: &[],
    },
    Milestone {
        id: "M6",
        name: "Components from npm",
        status: Status::Done,
        summary: "Use JavaScript components from npm, like charts, as islands. Node is needed \
            only while building, never on your server.",
        done: &[
            "esbuild bundles them, with Preact as the default and React through its \
             compatibility layer.",
            "<JsIsland> mounts a component over HTML the server rendered, now, when seen, when \
             idle or on first use.",
            "A Recharts chart on a Coldforge page, with a table for readers without JavaScript.",
            "Rust islands hear a component's events, typed.",
            "coldforge build prints what each component costs, and a budget fails the build.",
            "coldforge new --js starts a project with a component and a Dockerfile stage for npm.",
        ],
        left: &[],
    },
    Milestone {
        id: "M7",
        name: "Caching and static pages",
        status: Status::Done,
        summary: "Cache pages and data, refresh them when something changes, and build pages \
            that never change ahead of time.",
        done: &[
            "Cache a page or a piece of data for a set time, or until a tag says it changed.",
            "Forms on cached pages keep each visitor's own CSRF token.",
            "Static pages, rendered when the server starts and kept until a tag drops them.",
            "Pages built ahead of time into a folder of HTML, for a CDN or any static host.",
            "One cache shared by several instances of the app, through Redis.",
        ],
        left: &[],
    },
    Milestone {
        id: "M8",
        name: "Version 0.1",
        status: Status::Planned,
        summary: "The first release meant for real use: one file to deploy with everything \
            inside, full docs, and an API that stops changing every week.",
        done: &[
            "Early crates on crates.io (0.0.9), and cargo install coldforge-cli works.",
            "This website, built with Coldforge.",
            "Every file embedded in the app binary, and a ready-made Dockerfile from coldforge new.",
            "A database starter, coldforge new --db sqlite, and Tailwind CSS without Node.",
        ],
        left: &["Release 0.1."],
    },
];

/// Shipped work, newest first: date, what it is, a link to read more.
const SHIPPED: [(&str, &str, &str); 33] = [
    (
        "19 Dec",
        "Version 0.0.9 on crates.io: npm components, markup hot reload and Redis",
        "https://github.com/konstantinos193/coldforge/releases/tag/v0.0.9",
    ),
    ("19 Dec", "Components from npm, mounted with <JsIsland>", "/docs/npm"),
    ("19 Dec", "Edits to HTML show without recompiling", "/docs/cli"),
    (
        "19 Dec",
        "The whole site as a folder of HTML, and one cache across instances with Redis",
        "/docs/streaming#export",
    ),
    (
        "19 Dec",
        "Revocable sessions, rate limits in coldforge.toml and certificates that reload",
        "/docs/sessions#store",
    ),
    (
        "18 Dec",
        "Every open issue fixed, #84 to #99",
        "https://github.com/konstantinos193/coldforge/pull/102",
    ),
    (
        "14 Dec",
        "Version 0.0.7 on crates.io: loading.rs and static pages",
        "/blog/coldforge-0-0-7",
    ),
    (
        "14 Dec",
        "loading.rs, and static pages rendered when the server starts",
        "/docs/streaming#loading",
    ),
    (
        "14 Dec",
        "Version 0.0.6 on crates.io: streaming, caching and 26 fixes",
        "/blog/coldforge-0-0-6",
    ),
    (
        "14 Dec",
        "Streaming with <Await>, and pages and data kept in memory",
        "/docs/streaming",
    ),
    (
        "14 Dec",
        "Every open issue fixed, #49 to #75",
        "/blog/coldforge-0-0-6#fixes",
    ),
    (
        "13 Dec",
        "Version 0.0.5 on crates.io: lists in islands, SQLite and Tailwind, a security audit",
        "/blog/coldforge-0-0-5",
    ),
    (
        "13 Dec",
        "Nine fixes from an audit against Next.js advisory classes",
        "/blog/coldforge-0-0-5#security",
    ),
    (
        "13 Dec",
        "Islands show, hide and repeat parts of the page",
        "/docs/islands#structure",
    ),
    (
        "13 Dec",
        "A smaller islands download, and forms sent without a page load",
        "/blog/coldforge-0-0-5#bundle",
    ),
    (
        "13 Dec",
        "coldforge new --islands and --db sqlite, and Tailwind without Node",
        "/blog/coldforge-0-0-5#new-flags",
    ),
    (
        "13 Dec",
        "A configurable upload limit, clearer compile errors and error pages in coldforge routes",
        "/blog/coldforge-0-0-5#smaller-changes",
    ),
    (
        "8 Dec",
        "Version 0.0.4 on crates.io: every dependency current, Rust 1.91",
        "/blog/coldforge-0-0-4",
    ),
    (
        "8 Dec",
        "Answers sent before a request was read now arrive",
        "/blog/coldforge-0-0-4#lingering-close",
    ),
    (
        "7 Dec",
        "Version 0.0.3 on crates.io, with islands that wait and call actions",
        "https://crates.io/crates/coldforge",
    ),
    ("7 Dec", "Islands call server actions, typed", "/docs/islands#actions"),
    (
        "5 Dec",
        "Islands that load when seen, when idle or on first use",
        "/docs/islands#load",
    ),
    (
        "5 Dec",
        "Version 0.0.2 on crates.io, with islands and the hardening",
        "https://crates.io/crates/coldforge",
    ),
    (
        "5 Dec",
        "Islands: a counter that runs in the browser",
        "https://github.com/konstantinos193/coldforge/pull/28",
    ),
    (
        "5 Dec",
        "A config file, a health check and a Dockerfile",
        "https://github.com/konstantinos193/coldforge/pull/28",
    ),
    (
        "5 Dec",
        "Hardening from real attack traffic",
        "https://github.com/konstantinos193/coldforge/pull/26",
    ),
    (
        "4 Dec",
        "Version 0.0.1 on crates.io",
        "https://crates.io/crates/coldforge",
    ),
    ("4 Dec", "HTTPS with post-quantum key exchange", "/docs/encryption"),
    (
        "2 Dec",
        "Stylesheets with long-lived caching",
        "https://github.com/konstantinos193/coldforge/pull/14",
    ),
    (
        "2 Dec",
        "File uploads",
        "https://github.com/konstantinos193/coldforge/pull/13",
    ),
    ("2 Dec", "Encrypted sessions and flash messages", "/docs/sessions"),
    (
        "2 Dec",
        "Error and not-found pages",
        "https://github.com/konstantinos193/coldforge/pull/10",
    ),
    ("2 Dec", "The coldforge command and live reload", "/docs/cli"),
];

/// Out of scope for 0.1, so nobody waits for them.
const NOT_PLANNED: [&str; 6] = [
    "Image optimisation",
    "Routing by language (i18n)",
    "Edge or serverless runtimes",
    "React Server Components",
    "Server rendering of npm components",
    "A hosting platform",
];

#[page(static)]
fn page() -> View {
    let done = MILESTONES.iter().filter(|m| m.status == Status::Done).count();
    let active = MILESTONES.iter().filter(|m| m.status == Status::InProgress).count();
    let percent = done * 100 / MILESTONES.len();
    view! {
        <main class="roadmap">
            <p class="crumbs">"Project"</p>
            <h1>"Roadmap"</h1>
            <p class="lede">
                "What works today, what is being built and what comes next. Coldforge is "
                "pre-alpha: you can build with it, but expect breaking changes before 0.1."
            </p>
            <p class="updated">
                "Updated " {UPDATED} ". The detailed checklist is "
                <a href={format!("{GITHUB}/blob/main/ROADMAP.md")}>"ROADMAP.md"</a> " on GitHub."
            </p>

            <div class="stats">
                <div><strong>"0.0.9"</strong><span>"on crates.io"</span></div>
                <div><strong>{done} " of " {MILESTONES.len()}</strong><span>"milestones done"</span></div>
                <div><strong>{active}</strong><span>"in progress"</span></div>
            </div>
            <div class="progress"><span style={format!("width: {percent}%")}></span></div>

            <h2 id="today">"What you can build today"</h2>
            <p>
                "A server-rendered website or app in Rust, shipped as one binary: pages and "
                "layouts from folders, forms that work without JavaScript, sign-in with "
                "sessions, file uploads, error pages and HTTPS, with a config file and a "
                "Dockerfile to deploy it. Start with islands or a SQLite database from "
                <code>"coldforge new"</code> ", and style it with Tailwind, no Node needed. Pages "
                "send no JavaScript unless they use an island. Slow parts can stream in with "
                <code>"<Await>"</code> ", a " <code>"loading.rs"</code> " shows while a slow page "
                "renders, and pages and data can be kept in memory or Redis, or written ahead "
                "of time as a folder of HTML. A chart or a date picker can come from npm: Node "
                "builds it, and the server never runs it."
            </p>
            <p>
                "Not there yet: a stable API, and islands with more room under their size "
                "budget. "
                <a href={Route::Docs}>"Start with the docs"</a> ", or see "
                <a href={Route::Compare}>"which Rust framework to use until then"</a> "."
            </p>

            <h2 id="milestones">"Milestones"</h2>
            <ol class="milestones">
                {MILESTONES.iter().map(|m| {
                    let class = m.status.class();
                    view! {
                        <li class={class}>
                            <span class="milestone-dot"></span>
                            <div class="milestone-body">
                                <p class="milestone-id">{m.id}</p>
                                <h3>{m.name}</h3>
                                <p>{m.summary}</p>
                                <details class="milestone-more">
                                    <summary>"What is done and what is left"</summary>
                                    {(!m.done.is_empty()).then(|| view! {
                                        <p class="list-title">"Done"</p>
                                        <ul class="checks done">
                                            {m.done.iter().map(|item| view! { <li>{*item}</li> }).collect::<Vec<_>>()}
                                        </ul>
                                    })}
                                    {(!m.left.is_empty()).then(|| view! {
                                        <p class="list-title">"Left"</p>
                                        <ul class="checks">
                                            {m.left.iter().map(|item| view! { <li>{*item}</li> }).collect::<Vec<_>>()}
                                        </ul>
                                    })}
                                </details>
                            </div>
                            <span class="milestone-status">{m.status.label()}</span>
                        </li>
                    }
                }).collect::<Vec<_>>()}
            </ol>

            <h2 id="shipped">"Recently shipped"</h2>
            <ul class="shipped">
                {SHIPPED.iter().map(|(date, what, link)| view! {
                    <li><time>{*date}</time><a href={*link}>{*what}</a></li>
                }).collect::<Vec<_>>()}
            </ul>

            <h2 id="not-planned">"Not planned for 0.1"</h2>
            <p>"So nobody waits for them:"</p>
            <ul class="not-planned">
                {NOT_PLANNED.iter().map(|item| view! { <li>{*item}</li> }).collect::<Vec<_>>()}
            </ul>
        </main>
    }
}
