use coldforge::prelude::*;

use crate::Route;
use crate::_components::ui::*;
use crate::highlight::Lang;

const TOC: &[(&str, &str)] = &[
    ("requirements", "Requirements"),
    ("install", "Install the CLI"),
    ("create", "Create a project"),
    ("project-structure", "Project structure"),
    ("your-first-page", "Your first page"),
    ("example", "A bigger example"),
];

const INSTALL: &str = "cargo install coldforge-cli";

const CREATE: &str = "coldforge new my-app
cd my-app
coldforge dev";

const STRUCTURE: &[TreeRow] = &[
    (0, "my-app", true, false),
    (1, "app", true, false),
    (2, "layout.rs", false, false),
    (2, "not_found.rs", false, false),
    (2, "page.rs", false, true),
    (1, "src", true, false),
    (2, "lib.rs", false, false),
    (2, "main.rs", false, false),
    (1, "styles", true, false),
    (2, "app.css", false, false),
    (1, "build.rs", false, false),
    (1, "Cargo.toml", false, false),
    (1, "coldforge.toml", false, false),
    (1, "Dockerfile", false, false),
];

const LIB: &str = "coldforge::app!();";

const MAIN: &str = "#[tokio::main]
async fn main() -> std::io::Result<()> {
    coldforge::serve(my_app::router()).await
}";

const PAGE: &str = r#"use coldforge::prelude::*;

#[page(static)]
fn page() -> View {
    view! {
        <h1>"Hello"</h1>
        <p>"Rendered on the server."</p>
    }
}"#;

const EXAMPLE: &str = "git clone https://github.com/konstantinos193/coldforge
cd coldforge
cargo run -p hello";

#[page(static)]
fn page() -> View {
    view! {
        <DocPage section="Getting started" title="Installation" toc={TOC}
            next={Some((Route::DocsRouting, "Routing"))}>
            <p class="lede">
                "Install the " <code>"coldforge"</code> " command, create a project, and run it "
                "with live reload. Coldforge is pre-alpha, so expect the API to change between "
                "releases. Not sure it fits? " <a href={Route::Compare}>"Compare Rust web frameworks"</a>
                " first."
            </p>

            <h2 id="requirements">"Requirements"</h2>
            <ul>
                <li>"Rust 1.100 or newer (edition 2024)."</li>
                <li>"Linux, macOS or Windows. CI runs on all three."</li>
            </ul>

            <h2 id="install">"Install the CLI"</h2>
            <Code lang={Lang::Shell} file="Terminal" code={INSTALL} />

            <h2 id="create">"Create a project"</h2>
            <Code lang={Lang::Shell} file="Terminal" code={CREATE} />
            <p>
                "Add " <code>"--islands"</code> " for a project with a Rust island already set up, "
                "or " <code>"--db sqlite"</code> " for one with a database. They combine. The "
                <a href={Route::DocsCli}>"CLI page"</a> " lists what each one writes."
            </p>
            <p>
                "Open " <code>"http://127.0.0.1:3000"</code> ". Edit " <code>"app/page.rs"</code>
                " and save: " <code>"coldforge dev"</code> " rebuilds, restarts the server and "
                "reloads the browser. If the code does not compile, the errors appear over the page "
                "until you fix them. " <a href={Route::DocsCli}>"Every command and its options"</a>
                " has a page of its own."
            </p>

            <h2 id="project-structure">"Project structure"</h2>
            <p>"A project is a normal Cargo package with an app/ folder next to src/."</p>
            <FileTree rows={STRUCTURE} url="/" />
            <ul>
                <li><code>"app/"</code> " holds the routes. Each folder is a URL segment."</li>
                <li><code>"styles/"</code> " holds CSS. Every file in it is joined into one stylesheet that every page links, under a hashed URL that is cached for a year."</li>
                <li><code>"public/"</code> " is where static files go, if you have any. They are served from the root URL."</li>
                <li><code>"coldforge.toml"</code> " holds the " <a href={Route::DocsConfiguration}>"settings"</a> ", and the " <code>"Dockerfile"</code> " builds the app from its lockfile into a small image."</li>
                <li><code>"build.rs"</code> " turns app/ into Rust code at build time."</li>
            </ul>
            <p>
                <code>"app!()"</code> " includes the generated code and defines "
                <code>"router()"</code> " and the " <code>"Route"</code> " enum. With shared "
                "state, write " <code>"app!(state = crate::AppState)"</code> "."
            </p>
            <Code file="src/lib.rs" code={LIB} />
            <Code file="src/main.rs" code={MAIN} />

            <h2 id="your-first-page">"Your first page"</h2>
            <Code file="app/page.rs" code={PAGE} />
            <p>
                "Text inside " <code>"view!"</code> " goes in string literals, so spaces and "
                "punctuation come out exactly as written. Everything is HTML-escaped."
            </p>
            <Note>
                <p>
                    <strong>"Good to know: "</strong>
                    "every save recompiles the app, which takes a few seconds. Markup edits "
                    "without a recompile are the next step of the "
                <a href={Route::Roadmap}>"dev loop milestone"</a> "."
                </p>
            </Note>

            <h2 id="example">"A bigger example"</h2>
            <p>"The repository's hello example has nested layouts, dynamic routes and a form:"</p>
            <Code lang={Lang::Shell} file="Terminal" code={EXAMPLE} />
            <p>"Open " <code>"http://127.0.0.1:3000/rooms/1"</code> " and send the booking form."</p>
        </DocPage>
    }
}
