//! Coldforge next to Leptos. What it says about Leptos comes from the Leptos book and README.

use coldforge::prelude::*;

use crate::Route;

/// The question, the answer for Leptos, and for Coldforge.
const ROWS: [(&str, &str, &str); 7] = [
    ("In the browser", "By default the whole app, as WebAssembly. Islands mode is opt-in", "Nothing. Islands are the only code that runs there"),
    ("Interactivity", "Signals everywhere: lists, conditions, client-side navigation", "Signals in islands: text, attributes, conditions and keyed lists. No client-side navigation"),
    ("Routes", "Declared in code with the router's components", "Folders in app/"),
    ("Forms", "ActionForm works without WebAssembly", "ActionForm too, with field errors and old input returned. Sent with fetch when an island's script is on the page"),
    ("Server", "Axum or Actix Web", "Axum"),
    ("Build", "cargo-leptos", "cargo, or the coldforge command"),
    ("Maturity", "Since 2022. Its README calls the APIs basically settled", "Pre-alpha, first released in December 2026"),
];

#[page]
fn page() -> View {
    view! {
        <main class="blog">
            <article class="prose post">
                <p class="crumbs"><a href={Route::Compare}>"Compare"</a> <span>"/"</span> "Leptos"</p>
                <h1>"Coldforge vs Leptos"</h1>
                <p class="lede">
                    "Pick Leptos when the app lives in the browser: live updates, rich "
                    "interaction, navigation without page loads. Pick Coldforge when it is pages "
                    "and forms, and you want the browser to receive plain HTML. Leptos is far more "
                    "mature."
                </p>

                <h2 id="difference">"The differences that matter"</h2>
                <div class="table">
                    <table>
                        <thead><tr><th>"Question"</th><th>"Leptos"</th><th>"Coldforge"</th></tr></thead>
                        <tbody>
                            {ROWS.iter().map(|(question, leptos, ours)| view! {
                                <tr><td>{*question}</td><td>{*leptos}</td><td>{*ours}</td></tr>
                            }).collect::<Vec<_>>()}
                        </tbody>
                    </table>
                </div>

                <h2 id="starting-point">"They start from opposite ends"</h2>
                <p>
                    "Leptos starts from a reactive app. It renders that app on the server for a "
                    "fast first view, then the browser downloads it as WebAssembly and takes over. "
                    "Islands mode turns this around, so only the parts you mark are sent. "
                    <a href="https://book.leptos.dev/islands.html">"The Leptos book's islands guide"</a>
                    " is worth reading whichever you choose."
                </p>
                <p>
                    "Coldforge starts from the HTML page and has no other mode. "
                    <a href={Route::DocsIslands}>"An island is a component you opt in to"</a>
                    ", it can wait until it scrolls into view, and a page without one has no script "
                    "tag. What it cannot do is the reason to choose Leptos. Inside an island, signals "
                    "update text and attributes and show, hide and reorder elements, but there is "
                    "no navigation without a page load, and the page is not one reactive app."
                </p>

                <h2 id="forms">"Forms"</h2>
                <p>
                    "Both send a real HTML form, so both work before the WebAssembly loads. In "
                    "Leptos the server function's result arrives as a reactive value that you "
                    "render. In Coldforge the action returns " <code>"Invalid"</code> ", and the "
                    "page renders again with "
                    <a href={Route::DocsActions}>"the errors next to each field and the input kept"</a>
                    ". CSRF tokens are checked on every action."
                </p>

                <h2 id="choose-leptos">"Choose Leptos if"</h2>
                <ul>
                    <li>"The interface reacts to every keystroke: an editor, a chart, a chat."</li>
                    <li>"You want navigation without full page loads."</li>
                    <li>"You need a community, examples and libraries today."</li>
                    <li>"You want to run on Actix Web, or without a server at all."</li>
                </ul>
                <p>
                    "If the app must also run on desktop or phones, look at Dioxus: "
                    <a href={Route::CompareLeptosVsDioxus}>"we put Leptos and Dioxus side by side"</a> "."
                </p>

                <h2 id="choose-coldforge">"Choose Coldforge if"</h2>
                <ul>
                    <li>"Most pages are read, or filled in and sent."</li>
                    <li>
                        "You want routes from folders, and "
                        <a href={format!("{}#typed-links", Route::DocsRouting)}>"links the compiler checks"</a> "."
                    </li>
                    <li>
                        "You want "
                        <a href={Route::DocsDeploying}>"one executable to copy to the server"</a>
                        ", with no folder of assets beside it."
                    </li>
                    <li>"You are fine with an early project that changes between releases."</li>
                </ul>
                <p>
                    "Still deciding? " <a href={Route::Compare}>"All the Rust web frameworks we compared"</a>
                    ", or " <a href={Route::CompareNextjs}>"what changes if you come from Next.js"</a> "."
                </p>
            </article>
        </main>
    }
}
