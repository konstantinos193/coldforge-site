//! Coldforge next to Next.js, for people looking for the same shape in Rust. What it says about
//! Next.js comes from the Next.js documentation.

use coldforge::prelude::*;

use crate::Route;

/// What each Next.js App Router convention is called in Coldforge.
const MAPPING: [(&str, &str); 9] = [
    ("app/page.tsx", "app/page.rs"),
    ("layout.tsx", "layout.rs"),
    ("route.ts", "route.rs"),
    ("not-found.tsx, error.tsx", "not_found.rs, error.rs"),
    ("proxy.ts (middleware.ts before)", "middleware.rs"),
    ("[id], [...slug], (group)", "[id], [...slug], (group)"),
    ("generateMetadata", "metadata()"),
    ("'use server'", "#[action]"),
    ("'use client'", "#[island], compiled to WebAssembly"),
];

/// What you give up: what Next.js has, and where Coldforge stands.
const MISSING: [(&str, &str); 6] = [
    ("React and npm components", "Mounted in the browser with <JsIsland>; not rendered on the server"),
    ("Streaming", "<Await> streams slow parts; loading.rs shows while a page renders"),
    ("Caching and revalidation", "Pages and data in memory or Redis, by tag; static pages rendered at start or exported as HTML"),
    ("Image optimisation", "Not planned for 0.1"),
    ("Edge and serverless", "Not planned for 0.1"),
    ("Client-side navigation", "Links load the next page"),
];

#[page]
fn page() -> View {
    view! {
        <main class="blog">
            <article class="prose post">
                <p class="crumbs"><a href={Route::Compare}>"Compare"</a> <span>"/"</span> "Next.js"</p>
                <h1>"Coldforge vs Next.js"</h1>
                <p class="lede">
                    "Coldforge borrows the Next.js App Router's shape (an app folder, nested "
                    "layouts, server actions) and drops React and Node. It suits a Rust team that "
                    "serves pages and forms. If you need React's ecosystem, stay with Next.js."
                </p>

                <h2 id="carries-over">"What carries over"</h2>
                <p>"If you know the App Router, you know where the files go:"</p>
                <div class="table">
                    <table>
                        <thead><tr><th>"Next.js"</th><th>"Coldforge"</th></tr></thead>
                        <tbody>
                            {MAPPING.iter().map(|(next, ours)| view! {
                                <tr><td><code>{*next}</code></td><td><code>{*ours}</code></td></tr>
                            }).collect::<Vec<_>>()}
                        </tbody>
                    </table>
                </div>
                <p>
                    "The details are under " <a href={Route::DocsRouting}>"file-based routing in Rust"</a>
                    " and " <a href={Route::DocsComponents}>"components with the view! macro"</a>
                    ", which reads like JSX."
                </p>

                <h2 id="different">"What is different"</h2>
                <ul>
                    <li>
                        <strong>"What you deploy."</strong> " Next.js runs on a Node.js server, or "
                        "exports static files. Coldforge compiles to "
                        <a href={Route::DocsDeploying}>"a single binary with everything inside"</a>
                        ", and nothing else is installed on the server."
                    </li>
                    <li>
                        <strong>"What the browser gets."</strong> " A Next.js page loads React to "
                        "run Client Components and navigation. A Coldforge page is HTML and CSS, "
                        "unless it holds " <a href={Route::DocsIslands}>"an interactive island"</a> "."
                    </li>
                    <li>
                        <strong>"Links."</strong> " Next.js can check them in TypeScript when you turn "
                        "on typedRoutes. In Coldforge every link to a page is typed, with nothing "
                        "to turn on."
                    </li>
                    <li>
                        <strong>"Forms."</strong> " Server actions work without JavaScript in both. "
                        "Next.js compares the request's origin with the host; Coldforge checks "
                        <a href={format!("{}#csrf", Route::DocsActions)}>"a signed CSRF token"</a>
                        " on every one."
                    </li>
                    <li>
                        <strong>"Waiting."</strong> " Rust compiles. Every save rebuilds the app, "
                        "which takes seconds, where Next.js swaps the changed module."
                    </li>
                </ul>

                <h2 id="measured">"Measured side by side"</h2>
                <ul class="facts">
                    <li><strong>"449.6 KB"</strong><span>"of JavaScript with a text-only page in Next.js 16.5.1"</span></li>
                    <li><strong class="accent">"0 KB"</strong><span>"of JavaScript with the same page in Coldforge"</span></li>
                    <li><strong>"957 ms"</strong><span>"until a counter button worked on a slow phone, against 1,327 ms"</span></li>
                    <li><strong>"0.10 s"</strong><span>"to first paint with slow comments streamed, against 2.23 s"</span></li>
                </ul>
                <p>
                    "Next.js painted the counter page first (300 ms against 616 ms); the button "
                    "answered sooner in Coldforge. Every file and both builds are in "
                    <a href={Route::BlogPagesWithoutJavascript}>"the Next.js page-weight measurement"</a>
                    ". Streaming works like Suspense: "
                    <a href={Route::BlogStreamingMeasured}>"how <Await> took first paint from 2.23 s to 0.10 s"</a>
                    "."
                </p>

                <h2 id="give-up">"What you give up"</h2>
                <div class="table">
                    <table>
                        <thead><tr><th>"Next.js has"</th><th>"Coldforge"</th></tr></thead>
                        <tbody>
                            {MISSING.iter().map(|(feature, state)| view! {
                                <tr><td>{*feature}</td><td>{*state}</td></tr>
                            }).collect::<Vec<_>>()}
                        </tbody>
                    </table>
                </div>
                <p>
                    "Progress on these is on " <a href={Route::Roadmap}>"the Coldforge roadmap"</a>
                    ". The Coldforge side of Suspense and the data cache is "
                    <a href={Route::DocsStreaming}>"<Await>, cached() and revalidate_tag"</a> "."
                </p>

                <h2 id="choose-next">"Choose Next.js if"</h2>
                <ul>
                    <li>"Your team writes TypeScript, or you rely on React libraries."</li>
                    <li>"You need image handling, components rendered on the server by React, or edge functions."</li>
                    <li>"You need something proven in production. Coldforge is pre-alpha."</li>
                </ul>

                <h2 id="choose-coldforge">"Choose Coldforge if"</h2>
                <ul>
                    <li>"The rest of your system is Rust, and you want its types to reach the HTML."</li>
                    <li>"You want to run one small process, with no node_modules to keep patched."</li>
                    <li>"The site should work in full with JavaScript turned off."</li>
                </ul>
                <p>
                    "Other Rust options that cover part of Next.js are "
                    <a href={Route::CompareLeptos}>"Leptos, for reactive full-stack apps"</a>
                    ", and those in "
                    <a href={Route::Compare}>"the full framework comparison"</a> "."
                </p>
                <p class="trademark">{crate::TRADEMARK}</p>
            </article>
        </main>
    }
}
