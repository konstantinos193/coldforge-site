//! Leptos next to Dioxus, for people choosing a Rust UI framework. Facts come from their READMEs,
//! docs.rs, release notes and crates.io; the hub's `CHECKED` date covers the versions here too.

use coldforge::prelude::*;

use crate::Route;
use crate::_components::ui::*;

/// The question, the answer for Leptos, and for Dioxus.
const ROWS: [(&str, &str, &str); 9] = [
    ("Latest stable", "0.8.23, with 0.9 in release candidates", "0.7.10, with 0.8 in alphas"),
    ("Runs on", "The web", "Web, desktop and mobile from one codebase"),
    ("Updates the page with", "Fine-grained signals, no virtual DOM", "A virtual DOM, with signals for state"),
    ("Markup", "The view! macro, close to HTML, or a builder API", "The rsx! macro, its own syntax"),
    ("Server", "Axum or Actix Web", "Axum, through Dioxus fullstack"),
    ("Server rendering", "SSR, hydration, streaming and an islands mode", "SSR and streaming in Dioxus fullstack"),
    ("Calls to the server", "#[server] functions", "Server functions"),
    ("Tooling", "cargo-leptos, or Trunk for browser-only apps", "The dx CLI: markup hot reload, bundling for each platform"),
    ("Minimum Rust", "1.88", "1.83"),
];

const LEPTOS: &str = r#"use leptos::prelude::*;

#[component]
fn Counter() -> impl IntoView {
    let (count, set_count) = signal(0);
    view! {
        <button on:click=move |_| set_count.update(|n| *n += 1)>
            "Clicked " {count} " times"
        </button>
    }
}"#;

const DIOXUS: &str = r#"use dioxus::prelude::*;

#[component]
fn Counter() -> Element {
    let mut count = use_signal(|| 0);
    rsx! {
        button { onclick: move |_| count += 1, "Clicked {count} times" }
    }
}"#;

#[page]
fn page() -> View {
    view! {
        <main class="blog">
            <article class="prose post">
                <p class="crumbs"><a href={Route::Compare}>"Compare"</a> <span>"/"</span> "Leptos vs Dioxus"</p>
                <h1>"Leptos vs Dioxus"</h1>
                <p class="lede">
                    "Both write the interface in Rust and run it as WebAssembly. Pick Dioxus if "
                    "the same app must also ship on desktop or phones. Pick Leptos if it only "
                    "lives on the web and you want fine-grained updates, server rendering and "
                    "islands. Neither is 1.0 yet."
                </p>
                <Note>
                    <p>
                        <strong>"Who is writing: "</strong>
                        "we make Coldforge, a server-rendered framework that neither of these "
                        "replaces. Every fact below links back to where it came from."
                    </p>
                </Note>

                <h2 id="difference">"The differences that matter"</h2>
                <div class="table">
                    <table>
                        <thead><tr><th>"Question"</th><th>"Leptos"</th><th>"Dioxus"</th></tr></thead>
                        <tbody>
                            {ROWS.iter().map(|(question, leptos, dioxus)| view! {
                                <tr><td>{*question}</td><td>{*leptos}</td><td>{*dioxus}</td></tr>
                            }).collect::<Vec<_>>()}
                        </tbody>
                    </table>
                </div>
                <p>
                    "Sources: the "
                    <a href="https://github.com/leptos-rs/leptos/blob/main/README.md">"Leptos README"</a>
                    ", " <a href="https://docs.rs/leptos/latest/leptos/">"docs"</a> " and "
                    <a href="https://github.com/leptos-rs/leptos/releases">"releases"</a> ", the "
                    <a href="https://github.com/DioxusLabs/dioxus/blob/main/README.md">"Dioxus README"</a>
                    ", " <a href="https://dioxuslabs.com/learn/0.7/">"guide"</a> " and "
                    <a href="https://github.com/DioxusLabs/dioxus/releases">"releases"</a>
                    ", and crates.io for versions, checked on 13 December 2026."
                </p>

                <h2 id="same-component">"The same counter in both"</h2>
                <p>"A button that counts its clicks. In Leptos:"</p>
                <Code file="src/app.rs" code={LEPTOS} />
                <p>"In Dioxus:"</p>
                <Code file="src/app.rs" code={DIOXUS} />
                <p>
                    "Both keep the count in a signal. Leptos writes markup that reads like HTML "
                    "with Rust inside; Dioxus writes elements as Rust-like blocks and formats "
                    "values straight into strings."
                </p>

                <h2 id="rendering">"How the page updates"</h2>
                <p>
                    "Leptos has no virtual DOM. When a signal changes, it updates the one text "
                    "node or attribute that reads it, and the component function does not run "
                    "again. Dioxus keeps "
                    <a href="https://docs.rs/dioxus-core/latest/dioxus_core/">"a virtual DOM"</a>
                    " and sends the changes to whichever renderer is in use: the browser, a "
                    "desktop webview or a phone. That indirection is what lets one Dioxus app "
                    "run on every platform."
                </p>

                <h2 id="platforms">"Web only, or everywhere"</h2>
                <p>
                    "This decides it for most people. Leptos targets the web. Dioxus builds the "
                    "same code for web, desktop and mobile with " <code>"dx"</code>
                    ", and works on a native renderer of its own that its release notes call "
                    "experimental. If an app store is anywhere in your plans, start with Dioxus."
                </p>

                <h2 id="server">"Server rendering"</h2>
                <p>
                    "Leptos renders on the server ("
                    <a href={Route::CompareAxumVsActixWeb}>"on Axum or Actix Web"</a>
                    "), streams the HTML and hydrates it in the "
                    "browser. Its "
                    <a href="https://book.leptos.dev/islands.html">"islands mode"</a>
                    " sends WebAssembly only for the parts you mark, which keeps content pages "
                    "light. Dioxus fullstack runs on Axum, with server functions, streaming, "
                    "WebSockets and forms."
                </p>

                <h2 id="choose-leptos">"Choose Leptos if"</h2>
                <ul>
                    <li>"The app lives on the web, and you want the smallest possible updates."</li>
                    <li>"You want server rendering with islands, on Axum or Actix Web."</li>
                    <li>"You like markup that looks like HTML."</li>
                </ul>

                <h2 id="choose-dioxus">"Choose Dioxus if"</h2>
                <ul>
                    <li>"The same app must run on desktop or mobile, not only in the browser."</li>
                    <li>"You want one CLI that hot reloads markup and bundles for each platform."</li>
                    <li>"You come from React: components, hooks and a virtual DOM will feel familiar."</li>
                </ul>

                <h2 id="neither">"When neither fits"</h2>
                <p>
                    "If most pages are read or filled in and sent, a reactive app may be more than "
                    "you need. Coldforge renders plain HTML on the server and adds "
                    <a href={Route::DocsIslands}>"WebAssembly islands"</a>
                    " only where a page needs them. It is pre-alpha, and "
                    <a href={Route::CompareLeptos}>"Coldforge vs Leptos"</a>
                    " is honest about what it cannot do. Or see "
                    <a href={Route::Compare}>"all the Rust web frameworks we compared"</a> "."
                </p>
            </article>
        </main>
    }
}
