//! The hub of the comparisons: which Rust web framework fits which job. Facts about other
//! projects come from their own READMEs and crates.io; check them again when changing `CHECKED`.

use coldforge::prelude::*;

use crate::Route;
use crate::_components::ui::*;

/// The day the versions and descriptions below were last checked.
const CHECKED: &str = "19 December 2026";

/// One row: name, home, what it is, what to pick it for, latest stable version.
type Row = (&'static str, &'static str, &'static str, &'static str, &'static str);

const FRAMEWORKS: [Row; 8] = [
    (
        "Axum",
        "https://github.com/tokio-rs/axum",
        "HTTP routing and request handling, from the Tokio project",
        "JSON APIs and services",
        "0.8.9",
    ),
    (
        "Actix Web",
        "https://actix.rs",
        "A web framework with its own middleware and WebSockets",
        "APIs and real-time services",
        "4.24.2",
    ),
    (
        "Rocket",
        "https://rocket.rs",
        "A web framework built around route attributes",
        "Small apps and APIs with little setup",
        "0.5.4",
    ),
    (
        "Loco",
        "https://loco.rs",
        "Rails-style: models, jobs, mailers and generators, on Axum",
        "Database-backed apps in the style of Rails",
        "1.4.0",
    ),
    (
        "Leptos",
        "https://leptos.dev",
        "Reactive full-stack framework, in the browser and on the server",
        "Highly interactive web apps",
        "0.8.23",
    ),
    (
        "Dioxus",
        "https://dioxuslabs.com",
        "One codebase for web, desktop and mobile",
        "Apps that also ship on desktop or phones",
        "0.7.10",
    ),
    (
        "Topcoat",
        "https://github.com/tokio-rs/topcoat",
        "Server-rendered, with Rust expressions translated to JavaScript. Calls itself early-stage",
        "Server-rendered apps with small interactions",
        "0.12.1",
    ),
    (
        "Coldforge",
        "https://github.com/konstantinos193/coldforge",
        "Server-rendered, with file-based routes and forms that need no JavaScript. Released in December 2026",
        "Content sites and form-driven apps, as an early adopter",
        "0.1.0",
    ),
];

#[page]
fn page() -> View {
    view! {
        <main class="blog">
            <article class="prose post">
                <p class="crumbs">"Compare"</p>
                <h1>"Rust web frameworks compared"</h1>
                <p class="lede">
                    "The best Rust web framework depends on what runs in the browser. For an API, "
                    "pick Axum. For an app that lives in the browser, Leptos or Dioxus. For a "
                    "Rails-style app with a database, Loco. For pages rendered on the server, "
                    "look at Topcoat and Coldforge, and know that both are young."
                </p>
                <Note>
                    <p>
                        <strong>"Who is writing: "</strong>
                        "we make Coldforge, so weigh this accordingly. Where another framework "
                        "is the better choice, this page says so."
                    </p>
                </Note>

                <h2 id="at-a-glance">"Eight frameworks at a glance"</h2>
                <div class="table">
                    <table>
                        <thead><tr><th>"Framework"</th><th>"What it is"</th><th>"Pick it for"</th><th>"Stable"</th></tr></thead>
                        <tbody>
                            {FRAMEWORKS.iter().map(|(name, href, what, pick, version)| view! {
                                <tr><td><a href={*href}>{*name}</a></td><td>{*what}</td><td>{*pick}</td><td>{*version}</td></tr>
                            }).collect::<Vec<_>>()}
                        </tbody>
                    </table>
                </div>
                <p>
                    "Versions are the latest stable release on crates.io, checked on " {CHECKED} "."
                </p>

                <h2 id="api">"For an API: Axum or Actix Web"</h2>
                <p>
                    "If your server answers JSON and something else draws the interface, you need "
                    "a router, extractors and middleware, and both have them ("
                    <a href={Route::CompareAxumVsActixWeb}>"Axum vs Actix Web"</a>
                    " compares them in detail). Axum shares its "
                    "middleware with the rest of the Tower ecosystem, which is why Loco, "
                    "Coldforge and the server side of Dioxus are built on it. A framework "
                    "for pages adds nothing here: "
                    <a href={Route::CompareAxum}>"see where plain Axum is enough"</a> "."
                </p>

                <h2 id="interactive">"For an interactive app: Leptos or Dioxus"</h2>
                <p>
                    "An editor, a dashboard or anything that reacts to every click wants its "
                    "state in the browser. Leptos does that with fine-grained signals compiled "
                    "to WebAssembly, and can render on the server first. Dioxus does it too, and "
                    "ships the same code to desktop and mobile: "
                    <a href={Route::CompareLeptosVsDioxus}>"Leptos vs Dioxus"</a>
                    " puts them side by side. We also wrote up "
                    <a href={Route::CompareLeptos}>"Coldforge vs Leptos"</a> " in detail."
                </p>

                <h2 id="server-rendered">"For server-rendered pages: Topcoat or Coldforge"</h2>
                <p>
                    "A shop, a booking site, an admin panel or documentation is mostly pages and "
                    "forms. Server-side rendering sends finished HTML, so the first view needs no "
                    "script. The two differ in how the page becomes interactive:"
                </p>
                <ul>
                    <li>
                        "Topcoat translates marked Rust expressions to JavaScript. It comes from the "
                        "Tokio project and ships a UI component library, Topcoat UI. Islands and "
                        "validation are on its roadmap."
                    </li>
                    <li>
                        "Coldforge sends no script at all until a page uses an island: "
                        <a href={Route::DocsIslands}>"Rust compiled to WebAssembly"</a> ", or "
                        <a href={Route::DocsNpm}>"a component from npm"</a> ". Its "
                        <a href={Route::DocsActions}>"forms post without JavaScript"</a>
                        " and come back with field errors and what was typed. Routes are folders, "
                        "and a broken link does not compile."
                    </li>
                </ul>

                <h2 id="how-to-choose">"How to choose: three questions"</h2>
                <ul>
                    <li>
                        <strong>"Does it work with JavaScript off?"</strong> " If it should, start "
                        "from a server-rendered framework. If it cannot, start from a reactive one."
                    </li>
                    <li>
                        <strong>"Can you absorb breaking changes?"</strong> " If not, choose Axum, "
                        "Actix Web, Loco or Leptos. Coldforge and Topcoat both say to expect them."
                    </li>
                    <li>
                        <strong>"How much do you want decided for you?"</strong> " Loco brings an ORM, "
                        "jobs and mailers. Coldforge decides routing, rendering, forms and "
                        "sessions, offers a SQLite starter and leaves other databases to you. Axum decides almost nothing."
                    </li>
                </ul>

                <h2 id="questions">"Common questions"</h2>
                <h3>"Is there a Next.js for Rust?"</h3>
                <p>
                    "Nothing matches all of it. Coldforge copies the shape (an app folder, nested "
                    "layouts, server actions) without React or Node. The details are in "
                    <a href={Route::CompareNextjs}>"Next.js compared with Coldforge"</a> "."
                </p>
                <h3>"Can a Rust web app work without JavaScript?"</h3>
                <p>
                    "Yes. Any server framework can send plain HTML. Leptos forms and Coldforge "
                    "forms both post without JavaScript. This site is built with Coldforge and "
                    "ships none."
                </p>
                <h3>"Is Coldforge ready for production?"</h3>
                <p>
                    "For a small app you can keep an eye on, yes: updates within 0.1 do not break it, "
                    "and it runs this site. It is new, though, so for anything critical pick a "
                    "framework with more years behind it. "
                    <a href={Route::Roadmap}>"What works today and what is left"</a>
                    " is written down, milestone by milestone."
                </p>
                <h3>"How do I try it?"</h3>
                <p>
                    <a href={Route::Docs}>"Install the CLI and create a project"</a>
                    ". It takes four commands, and an edit to a page's HTML shows in the "
                    "browser without a rebuild."
                </p>
            </article>
        </main>
    }
}
