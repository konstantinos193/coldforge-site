//! The roadmap, for people who use Coldforge or are deciding whether to: what works today, what
//! is being built and what comes next, in plain words. The full checklist is ROADMAP.md.

use coldforge::prelude::*;

use crate::{GITHUB, Route};

/// When this page last matched ROADMAP.md on `main`.
const UPDATED: &str = "28 December 2026";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Done,
    InProgress,
    Planned,
}

impl Status {
    fn class(self) -> &'static str {
        match self {
            Self::Done => "rm-done",
            Self::InProgress => "rm-active",
            Self::Planned => "rm-planned",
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

const MILESTONES: [Milestone; 15] = [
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
        status: Status::Done,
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
            "A smaller download: serde_json left the browser, and the islands script went from \
             10.0 to 8.0 KB compressed.",
            "JavaScript from an island, inline or from a file.",
            "A form sent without a page load brings the next page's stylesheets and head tags.",
            "enhance={false} keeps one form out of that.",
        ],
        left: &[
            "Room under the size budget: the example's islands download is 58.0 KB of 60, so \
             the next island needs space made first.",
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
        status: Status::Done,
        summary: "The first release meant for real use: one file to deploy with everything \
            inside, full docs, and an API that stops changing every week.",
        done: &[
            "The crates on crates.io, and cargo install coldforge-cli.",
            "A public API that every 0.1 release keeps working.",
            "This website, built with Coldforge.",
            "Every file embedded in the app binary, and a ready-made Dockerfile from coldforge new.",
            "A database starter, coldforge new --db sqlite, and Tailwind CSS without Node.",
        ],
        left: &[],
    },
    Milestone {
        id: "M9",
        name: "Faster links",
        status: Status::Done,
        summary: "Pages open at once: the browser fetches them before the click, with no script of ours.",
        done: &[
            "Pages fetched ahead by the browser itself.",
            "Fetching ahead uses up no message and renews no session.",
            "No stale page after signing out or sending a form.",
            "A way to leave a link or a page out.",
            "Page transitions with CSS only.",
        ],
        left: &[],
    },
    Milestone {
        id: "M10",
        name: "Forms, part two",
        status: Status::Done,
        summary: "A form's rules are stated once, on the Rust struct. The browser checks them first and the server always checks them again, so the two never disagree.",
        done: &[
            "Rules on the struct: required, length, range, email, pattern and your own.",
            "The same rules as HTML attributes.",
            "Messages you can reword or translate.",
            "Large uploads written to disk as they arrive, with a limit per action.",
        ],
        left: &[],
    },
    Milestone {
        id: "M11",
        name: "Data, email and jobs",
        status: Status::Done,
        summary: "Send an email or run slow work after the page has answered. Jobs live in your own database and survive a restart, with no extra server to run.",
        done: &[
            "coldforge new --db postgres, next to sqlite.",
            "Background jobs, typed and tried again when they fail.",
            "Jobs on a schedule, run once across servers.",
            "Emails written with view!, shown on a local page while you develop.",
        ],
        left: &[],
    },
    Milestone {
        id: "M12",
        name: "Accounts",
        status: Status::Done,
        summary: "Sign-up, sign-in, password reset and pages only signed-in people see, written into your project as code you can change.",
        done: &[
            "coldforge new --auth, working with JavaScript off.",
            "The signed-in user as an argument of any page or action.",
            "A guard for a whole folder of pages.",
            "Hashed passwords, and sign-in limits per account.",
            "Sign out everywhere.",
        ],
        left: &[
            "Passkeys, and signing in with another provider.",
        ],
    },
    Milestone {
        id: "M13",
        name: "Live pages",
        status: Status::Done,
        summary: "When someone changes the data, every open page showing it updates by itself, with no WebAssembly and no code in the action.",
        done: &[
            "A block that updates when its cache tag is dropped.",
            "Rendered for each visitor, so private data stays private.",
            "Works across servers with Redis.",
            "Limits on open streams per visitor.",
        ],
        left: &[],
    },
    Milestone {
        id: "M14",
        name: "Dev loop, part two",
        status: Status::InProgress,
        summary: "Less waiting: a code edit on the page in under a second, down from 1.6, and a coldforge command that installs without compiling.",
        done: &[
            "Ready-made coldforge binaries for Linux, Windows and macOS.",
            "New projects rebuild in about 2.8 seconds on Windows, down from 4.1 to 4.7, by leaving out debug information.",
        ],
        left: &[
            "Less generated code in every project.",
            "An experiment with replacing Rust code in the running app.",
            "A shorter first build.",
        ],
    },
];

/// Versions on crates.io, newest first: version, date, what it brought, its notes.
const RELEASES: [(&str, &str, &str, &str); 10] = [
    (
        "0.1.1",
        "28 Dec",
        "Accounts, live pages, jobs and email, form rules and faster links",
        "/blog/coldforge-0-1-1",
    ),
    ("0.1.0", "21 Dec", "An API that 0.1 releases keep, and 13 fixes", "/blog/coldforge-0-1-0"),
    ("0.0.9", "19 Dec", "npm components, markup hot reload and Redis", "/blog/coldforge-0-0-9"),
    ("0.0.7", "14 Dec", "loading.rs and static pages", "/blog/coldforge-0-0-7"),
    ("0.0.6", "14 Dec", "Streaming, caching and 26 fixes", "/blog/coldforge-0-0-6"),
    (
        "0.0.5",
        "13 Dec",
        "Lists in islands, SQLite and Tailwind, a security audit",
        "/blog/coldforge-0-0-5",
    ),
    ("0.0.4", "8 Dec", "Every dependency current, Rust 1.91", "/blog/coldforge-0-0-4"),
    ("0.0.3", "7 Dec", "Islands that wait and call actions", "https://crates.io/crates/coldforge/0.0.3"),
    ("0.0.2", "5 Dec", "Islands and the hardening", "https://crates.io/crates/coldforge/0.0.2"),
    ("0.0.1", "4 Dec", "The first release", "https://crates.io/crates/coldforge/0.0.1"),
];

/// Shipped work, newest first: date, what it is, a link to read more. Releases are in RELEASES.
const SHIPPED: [(&str, &str, &str); 34] = [
    ("28 Dec", "Accounts in one command, and guard.rs for private folders", "/docs/accounts"),
    ("28 Dec", "Pages that update when the data changes, with <Live>", "/docs/live"),
    ("28 Dec", "Background jobs in your own database, and email written with view!", "/docs/jobs"),
    ("28 Dec", "Form rules on the struct, checked by the browser and the server", "/docs/actions#validation"),
    ("28 Dec", "Pages fetched before the click", "/docs/links"),
    (
        "28 Dec",
        "The 11 open issues fixed, #125 to #136",
        "https://github.com/konstantinos193/coldforge/pull/137",
    ),
    ("21 Dec", "An API that every 0.1 release keeps working", "/blog/coldforge-0-1-0#stable"),
    (
        "21 Dec",
        "Every open issue fixed, #107 to #119",
        "https://github.com/konstantinos193/coldforge/pull/121",
    ),
    ("21 Dec", "Forms that opt out of being sent without a page load", "/docs/actions#fetch"),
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
        "loading.rs, and static pages rendered when the server starts",
        "/docs/streaming#loading",
    ),
    ("14 Dec", "Streaming with <Await>, and pages and data kept in memory", "/docs/streaming"),
    ("14 Dec", "Every open issue fixed, #49 to #75", "/blog/coldforge-0-0-6#fixes"),
    (
        "13 Dec",
        "Nine fixes from an audit against Next.js advisory classes",
        "/blog/coldforge-0-0-5#security",
    ),
    ("13 Dec", "Islands show, hide and repeat parts of the page", "/docs/islands#structure"),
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
        "Answers sent before a request was read now arrive",
        "/blog/coldforge-0-0-4#lingering-close",
    ),
    ("7 Dec", "Islands call server actions, typed", "/docs/islands#actions"),
    ("5 Dec", "Islands that load when seen, when idle or on first use", "/docs/islands#load"),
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
    ("4 Dec", "HTTPS with post-quantum key exchange", "/docs/encryption"),
    (
        "2 Dec",
        "Stylesheets with long-lived caching",
        "https://github.com/konstantinos193/coldforge/pull/14",
    ),
    ("2 Dec", "File uploads", "https://github.com/konstantinos193/coldforge/pull/13"),
    ("2 Dec", "Encrypted sessions and flash messages", "/docs/sessions"),
    ("2 Dec", "Error and not-found pages", "https://github.com/konstantinos193/coldforge/pull/10"),
    ("2 Dec", "The coldforge command and live reload", "/docs/cli"),
];

/// Not planned, so nobody waits for them.
const NOT_PLANNED: [&str; 6] = [
    "Image optimisation",
    "Routing by language (i18n)",
    "Edge or serverless runtimes",
    "React Server Components",
    "Server rendering of npm components",
    "A hosting platform",
];

/// What works today, each with the page that explains it.
const TODAY: [(&str, &str, Route); 10] = [
    ("Pages from folders", "Layouts, dynamic URLs and links the compiler checks.", Route::DocsRouting),
    ("Forms without JavaScript", "Actions with typed input and CSRF protection always on.", Route::DocsActions),
    ("Accounts", "Sign-up, sign-in and password reset, from one command.", Route::DocsAccounts),
    ("Live pages", "A list that updates in every open browser.", Route::DocsLive),
    ("Jobs and email", "Slow work after the answer, in your own database.", Route::DocsJobs),
    ("Islands in Rust", "Interactive parts of a page, the rest stays plain HTML.", Route::DocsIslands),
    ("Components from npm", "A chart or a date picker. Node builds it, the server never runs it.", Route::DocsNpm),
    ("Streaming and caching", "Slow parts stream in, pages are kept in memory or Redis.", Route::DocsStreaming),
    ("Databases and Tailwind", "SQLite or PostgreSQL from coldforge new, and Tailwind with no Node.", Route::DocsCli),
    ("One binary to deploy", "Every file inside, HTTPS, a config file and a Dockerfile.", Route::DocsDeploying),
];

/// The day of December in a date written like "19 Dec".
fn day(date: &str) -> Option<u32> {
    date.split_whitespace().next()?.parse().ok()
}

/// One column per day from the first shipped change to the last: how many changes went out,
/// and the versions released that day.
fn days() -> Vec<(u32, usize, Vec<&'static str>)> {
    let shipped: Vec<u32> = SHIPPED.iter().filter_map(|(date, _, _)| day(date)).collect();
    let (Some(&first), Some(&last)) = (shipped.iter().min(), shipped.iter().max()) else {
        return Vec::new();
    };
    (first..=last)
        .map(|d| {
            let changes = shipped.iter().filter(|&&s| s == d).count();
            let versions = RELEASES
                .iter()
                .filter(|(_, date, _, _)| day(date) == Some(d))
                .map(|(version, _, _, _)| *version)
                .collect();
            (d, changes, versions)
        })
        .collect()
}

#[page(static)]
fn page() -> View {
    let done = MILESTONES.iter().filter(|m| m.status == Status::Done).count();
    let days = days();
    let busiest = days.iter().map(|(_, n, _)| *n).max().unwrap_or(1).max(1);
    let release_days = |version: &str| {
        RELEASES.iter().find(|(v, _, _, _)| *v == version).and_then(|(_, date, _, _)| day(date))
    };
    let span = match (release_days(RELEASES[RELEASES.len() - 1].0), release_days(RELEASES[0].0)) {
        (Some(first), Some(last)) => last - first + 1,
        _ => 0,
    };
    // One line for each milestone to come; its items are in the list of milestones below.
    let next = MILESTONES.iter().filter(|m| m.status == Status::Planned);
    view! {
        <main class="forge roadmap">
            <div class="forge-band"></div>
            <div class="forge-wrap">
                <section class="forge-hero rm-hero">
                    <p class="forge-release">"Updated " {UPDATED} "."</p>
                    <h1>
                        "Roadmap: " {done} " of " {MILESTONES.len()} " milestones done. "
                        <span>"0.1 is out."</span>
                    </h1>
                    <p class="forge-lead">
                        "0.1 is the first release meant for real use: updates within 0.1 keep your app "
                        "working, and a breaking change waits for 0.2."
                    </p>
                    <div class="forge-actions">
                        <a class="forge-button" href={Route::Docs}>"Start with the docs"</a>
                        <a class="forge-button ghost" href={format!("{GITHUB}/blob/main/ROADMAP.md")}>"The full checklist on GitHub"</a>
                    </div>
                    <ol class="rm-strip" aria-label="Milestones">
                        {MILESTONES.iter().map(|m| view! {
                            <li class={m.status.class()}>
                                <a href={format!("#{}", m.id.to_lowercase())}>
                                    <span class="rm-strip-id">{m.id}</span>
                                    <span class="rm-strip-name">{m.name}</span>
                                    <span class="rm-strip-status">{m.status.label()}</span>
                                </a>
                            </li>
                        }).collect::<Vec<_>>()}
                    </ol>
                </section>

                <section class="forge-section" id="releases">
                    <h2>{RELEASES.len()} " releases on crates.io in " {span} " days"</h2>
                    <p class="forge-sub">
                        "Changes shipped each day. On the orange days a version went to crates.io."
                    </p>
                    <figure class="rm-days" aria-hidden="true">
                        {days.iter().map(|(d, changes, versions)| {
                            let class = if versions.is_empty() { "rm-day" } else { "rm-day release" };
                            // The tallest bar takes three quarters of the track, leaving room for its versions.
                            let height = format!("height: {}%", changes * 75 / busiest);
                            let versions: Vec<&str> = versions.iter().rev().copied().collect();
                            view! {
                                <div class={class}>
                                    <span class="rm-day-track">
                                        <span class="rm-day-version">{versions.join(" ")}</span>
                                        <span class="rm-day-bar" style={height}></span>
                                    </span>
                                    <span class="rm-day-date">{*d}</span>
                                </div>
                            }
                        }).collect::<Vec<_>>()}
                    </figure>
                    <p class="rm-days-axis">"December 2026"</p>
                    <div class="rm-releases">
                        {RELEASES.iter().map(|(version, date, what, link)| view! {
                            <a class="forge-row" href={*link}>
                                <span class="forge-row-label">{*version} "  " {*date}</span>
                                <span>{*what}</span>
                            </a>
                        }).collect::<Vec<_>>()}
                    </div>
                    <p class="forge-small rm-note">"0.0.8 never went to crates.io: its fixes went out in 0.0.9."</p>
                </section>

                <section class="forge-section rm-split" id="left">
                    <div>
                        <h2>"What comes next"</h2>
                        <p class="forge-sub">"In this order, in releases that keep your app working."</p>
                    </div>
                    <ul class="rm-todo">
                        {next.map(|m| view! {
                            <li><span class="forge-row-label">{m.name}</span><span>{m.summary}</span></li>
                        }).collect::<Vec<_>>()}
                    </ul>
                </section>

                <section class="forge-section" id="today">
                    <h2>"What you can build today"</h2>
                    <p class="forge-sub">
                        "A server-rendered website or app in Rust, shipped as one binary. Pages send "
                        "no JavaScript unless they use an island."
                    </p>
                    <div class="rm-today">
                        {TODAY.iter().map(|(name, what, route)| view! {
                            <a href={route.clone()}>
                                <strong>{*name}</strong>
                                <span>{*what}</span>
                            </a>
                        }).collect::<Vec<_>>()}
                    </div>
                    <p class="rm-not-yet">
                        "Not sure it fits? See "
                        <a class="forge-link" href={Route::Compare}>"which Rust framework to pick"</a> "."
                    </p>
                </section>

                <section class="forge-section" id="milestones">
                    <h2>"Milestones"</h2>
                    <ol class="rm-milestones">
                        {MILESTONES.iter().map(|m| {
                            let open = m.status == Status::InProgress;
                            view! {
                                <li class={m.status.class()} id={m.id.to_lowercase()}>
                                    <div class="rm-milestone-head">
                                        <p class="milestone-id">{m.id}</p>
                                        <span class="milestone-status">{m.status.label()}</span>
                                    </div>
                                    <div class="rm-milestone-body">
                                        <h3>{m.name}</h3>
                                        <p>{m.summary}</p>
                                        <details class="milestone-more" open={open}>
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
                                </li>
                            }
                        }).collect::<Vec<_>>()}
                    </ol>
                </section>

                <section class="forge-section rm-split" id="not-planned">
                    <div>
                        <h2>"Not planned"</h2>
                        <p class="forge-sub">"So nobody waits for them. If your app needs one, open an issue and say why."</p>
                    </div>
                    <ul class="not-planned">
                        {NOT_PLANNED.iter().map(|item| view! { <li>{*item}</li> }).collect::<Vec<_>>()}
                    </ul>
                </section>

                <section class="forge-section" id="shipped">
                    <details class="rm-log">
                        <summary>"Every change, day by day (" {SHIPPED.len()} ")"</summary>
                        <div class="rm-log-list">
                            {SHIPPED.iter().map(|(date, what, link)| view! {
                                <a class="forge-row" href={*link}>
                                    <span class="forge-row-label">{*date}</span>
                                    <span>{*what}</span>
                                </a>
                            }).collect::<Vec<_>>()}
                        </div>
                    </details>
                </section>

                <section class="forge-section">
                    <div class="forge-end">
                        <p>"Each release gets a post with what changed and what it measured."</p>
                        <div class="forge-actions">
                            <a class="forge-button" href="/blog/feed.xml">"Follow the RSS feed"</a>
                            <a class="forge-button ghost" href={GITHUB}>"Star on GitHub"</a>
                        </div>
                    </div>
                </section>
            </div>
        </main>
    }
}
