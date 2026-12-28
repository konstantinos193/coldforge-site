//! The install guide: four numbered steps from an empty folder to a page that updates on save.
//!
//! Every command output here was copied from a real run of coldforge 0.0.9, shortened only by
//! leaving out cargo's "Compiling" lines and a log line with a timestamp.

use coldforge::prelude::*;

use crate::Route;
use crate::_components::ui::*;
use crate::highlight::{Lang, highlight};

const TOC: &[(&str, &str)] = &[
    ("requirements", "Requirements"),
    ("install", "Install the CLI"),
    ("create", "Create a project"),
    ("run", "Run it"),
    ("edit", "Edit a page"),
    ("project-structure", "What is in the project"),
    ("problems", "If something goes wrong"),
    ("next", "Where to go next"),
];

const INSTALL: [Run; 1] = [("cargo install coldforge-cli", "")];

/// Without compiling: one static file, from the GitHub release.
const INSTALL_BINARY: &str = "# Linux: the finished command, into cargo's bin folder
name=coldforge-x86_64-unknown-linux-musl
curl -fsSL https://github.com/konstantinos193/coldforge/releases/latest/download/$name.tar.gz \\
  | tar -xz --strip-components 1 -C ~/.cargo/bin $name/coldforge

# Any system, with cargo-binstall
cargo binstall coldforge-cli";

const CREATE: [Run; 1] = [(
    "coldforge new my-app",
    "Created my-app. Next:

  cd my-app
  coldforge dev

Then open http://127.0.0.1:3000",
)];

/// What `coldforge new` adds with each flag, and what that needs from you once.
const FLAGS: &[(&str, &str, &str)] = &[
    (
        "--islands",
        "An islands/ crate with a counter that runs in the browser as WebAssembly.",
        "The wasm target. The command prints the rustup line.",
    ),
    (
        "--js",
        "A package.json (Preact, esbuild) and a component mounted with <JsIsland>.",
        "Node, then npm install",
    ),
    (
        "--db sqlite",
        "sqlx, a migrations/ folder and the connection pool in application state.",
        "Nothing",
    ),
    (
        "--db postgres",
        "The same, for a PostgreSQL server.",
        "A server, named by DATABASE_URL",
    ),
    (
        "--auth",
        "Sign-up, sign-in and password reset pages, as files of your project.",
        "Next to --db sqlite or --db postgres",
    ),
];

const RUN: [Run; 2] = [
    ("cd my-app", ""),
    (
        "coldforge dev",
        "coldforge dev: watching app/, src/ and public/ in /home/me/my-app
coldforge dev: building...
coldforge: COLDFORGE_SECRET is unset. Sessions and form tokens will expire on restart.
coldforge listening on http://127.0.0.1:3000
coldforge dev: ready on http://127.0.0.1:3000 in 175.7s",
    ),
];

/// The page `coldforge new` writes, with its two long lines broken between tokens.
const STARTER: &str = r#"use coldforge::prelude::*;

#[page]
fn page() -> View {
    view! {
        <h1>"Welcome to my-app"</h1>
        <p>
            "Edit " <code>"app/page.rs"</code> " and save. "
            <code>"coldforge dev"</code>
            " rebuilds and reloads this page."
        </p>
        <p>
            "Add a page by making a folder: "
            <code>"app/about/page.rs"</code> " answers "
            <code>"/about"</code> "."
        </p>
    }
}"#;

const MARKUP_LOG: &str = "coldforge dev: app/page.rs changed: markup updated without a rebuild (1 views differ from the build, 9 ms)";

const ABOUT: &str = r#"use coldforge::prelude::*;

#[page]
fn page() -> View {
    view! { <h1>"About"</h1> }
}"#;

/// What happens on save, by what the save changed.
const ON_SAVE: &[(&str, &str)] = &[
    (
        "Text, tags or static attributes inside view!",
        "Applied to the running app without a rebuild. The tab reloads.",
    ),
    (
        "Rust code, or a new file",
        "Rebuilds the app, restarts it and reloads the tab, in seconds.",
    ),
    (
        "Code that does not compile",
        "The compiler errors show over the page. The last good version keeps running.",
    ),
];

/// The files `coldforge new` writes, with what each one is for: tree guide, name, note.
const TREE: &[(&str, &str, &str)] = &[
    ("", "my-app/", ""),
    ("├── ", "app/", ""),
    ("│   ├── ", "layout.rs", "wraps every page"),
    ("│   ├── ", "not_found.rs", "URLs that match no page"),
    ("│   └── ", "page.rs", "/"),
    ("├── ", "src/", ""),
    ("│   ├── ", "lib.rs", "the app!() call"),
    ("│   └── ", "main.rs", "serves on HOST:PORT"),
    ("├── ", "styles/app.css", "bundled into one file"),
    ("├── ", "build.rs", "turns app/ into routes"),
    ("├── ", "Cargo.toml", ""),
    ("├── ", "coldforge.toml", "settings"),
    ("├── ", "Dockerfile", "a small release image"),
    ("└── ", "README.md", ""),
];

/// The notes start in this column, so they line up.
const TREE_NOTE_COLUMN: usize = 20;

const LIB: &str = "coldforge::app!();";

const MAIN: &str = r#"#[tokio::main]
async fn main() -> std::io::Result<()> {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).with_writer(std::io::stderr).init();
    coldforge::serve(my_app::router()).await
}"#;

const EXAMPLE: [Run; 3] = [
    ("git clone https://github.com/konstantinos193/coldforge", ""),
    ("cd coldforge", ""),
    ("cargo run -p hello", ""),
];

/// A code sample in a square frame, with the file name and a short note above it.
fn panel(file: &'static str, note: &'static str, code: &'static str) -> View {
    view! {
        <figure class="forge-code">
            <figcaption><span>{file}</span><span class="forge-code-note">{note}</span></figcaption>
            <pre><code>{highlight(code, Lang::Rust)}</code></pre>
        </figure>
    }
}

/// The project tree, one line per file, its note lined up in a column after the name.
fn tree() -> View {
    let lines = TREE.iter().enumerate().map(|(i, (guide, name, note))| {
        let used = guide.chars().count() + name.chars().count();
        let pad = " ".repeat(TREE_NOTE_COLUMN.saturating_sub(used).max(1));
        view! {
            {(i > 0).then_some("\n")}
            <span class="tree-guide">{*guide}</span>{*name}
            {(!note.is_empty()).then(|| view! { {pad} <span class="forge-out">{*note}</span> })}
        }
    });
    view! {
        <figure class="forge-code">
            <figcaption><span>"my-app"</span><span class="forge-code-note">"written by coldforge new"</span></figcaption>
            <pre><code>{lines.collect::<Vec<_>>()}</code></pre>
        </figure>
    }
}

/// One numbered step: a rail on the left with the number, the heading and its content.
fn step(n: &'static str, id: &'static str, title: &'static str, children: View) -> View {
    view! {
        <section class="step">
            <span class="step-n" aria-hidden="true">{n}</span>
            <h2 id={id}>{title}</h2>
            {children}
        </section>
    }
}

#[page(static)]
fn page() -> View {
    let flags = FLAGS.iter().map(|(flag, adds, needs)| {
        view! {
            <tr><td><code>{*flag}</code></td><td>{*adds}</td><td>{*needs}</td></tr>
        }
    });
    let on_save = ON_SAVE.iter().map(|(change, result)| {
        view! { <tr><td>{*change}</td><td>{*result}</td></tr> }
    });
    view! {
        <DocPage section="Getting started" title="Installation" toc={TOC}
            next={Some((Route::DocsRouting, "Routing"))}>
            <p class="lede">
                "Four steps take you from an empty folder to a page that updates when you save. "
                "Updates within 0.1 keep your app working. Not sure it fits? " <a href={Route::Compare}>"Compare Rust web frameworks"</a> " first."
            </p>

            <h2 id="requirements" class="start-req-title">"Requirements"</h2>
            <dl class="forge-list start-req">
                <div>
                    <dt>"Rust 1.100 or newer"</dt>
                    <dd>"Check with " <code>"rustc --version"</code> " and update with "
                        <code>"rustup update"</code> "."</dd>
                </div>
                <div>
                    <dt>"Linux, macOS or Windows"</dt>
                    <dd>"CI runs on all three."</dd>
                </div>
                <div>
                    <dt>"Node, only for npm components"</dt>
                    <dd>"Nothing else to install for a plain project."</dd>
                </div>
            </dl>

            <div class="steps">
                {step("1", "install", "Install the CLI", view! {
                    <p>"The " <code>"coldforge"</code> " command creates, runs and builds projects."</p>
                    {terminal(&INSTALL)}
                    <p>
                        "That compiles it. Each " <a href={format!("{}/releases", crate::GITHUB)}>"release"</a>
                        " also has it ready to run for Linux, Windows and macOS, on Intel and ARM (Windows: "
                        "Intel only), with a " <code>".sha256"</code> " file next to each:"
                    </p>
                    <Code lang={Lang::Shell} file="Terminal" code={INSTALL_BINARY} />
                })}

                {step("2", "create", "Create a project", view! {
                    {terminal(&CREATE)}
                    <p>
                        "Each flag adds one feature to the new project. They combine, and the "
                        "command prints the extra setup each one needs. The "
                        <a href={Route::DocsCli}>"CLI page"</a> " lists every file they write."
                    </p>
                    <div class="forge-table start-flags">
                        <table>
                            <thead><tr><th>"Flag"</th><th>"Adds"</th><th>"Needs, once"</th></tr></thead>
                            <tbody>{flags.collect::<Vec<_>>()}</tbody>
                        </table>
                    </div>
                })}

                {step("3", "run", "Run it", view! {
                    {terminal(&RUN)}
                    <p>
                        "Open " <a href="http://127.0.0.1:3000">"http://127.0.0.1:3000"</a>
                        ". The first build compiles every dependency, so it takes a few "
                        "minutes. After that, a rebuild only compiles your app."
                    </p>
                    <p>
                        "The " <code>"COLDFORGE_SECRET"</code> " line is expected while you "
                        "develop. A deployed app needs one: see "
                        <a href={Route::DocsConfiguration}>"Configuration"</a> "."
                    </p>
                })}

                {step("4", "edit", "Edit a page", view! {
                    <p>"This is the page you just opened:"</p>
                    {panel("app/page.rs", "written by coldforge new", STARTER)}
                    <p>
                        "Change the text in " <code>"<h1>"</code> " and save. Only HTML changed, "
                        "so the running app takes it without a rebuild and the tab reloads:"
                    </p>
                    <pre class="forge-term"><code><span class="forge-out">{MARKUP_LOG}</span></code></pre>
                    <p>
                        "Text inside " <code>"view!"</code> " goes in string literals, so spaces "
                        "and punctuation come out exactly as written. Everything is HTML-escaped."
                    </p>
                    <div class="forge-table start-save">
                        <table>
                            <thead><tr><th>"When you save"</th><th>"coldforge dev"</th></tr></thead>
                            <tbody>{on_save.collect::<Vec<_>>()}</tbody>
                        </table>
                    </div>
                    <p>
                        "A new folder with a " <code>"page.rs"</code> " is a new URL. Save this "
                        "and " <code>"/about"</code> " answers after the rebuild:"
                    </p>
                    {panel("app/about/page.rs", "answers /about", ABOUT)}
                })}
            </div>

            <h2 id="project-structure">"What is in the project"</h2>
            <p>"A project is a normal Cargo package with an app/ folder next to src/."</p>
            {tree()}
            <ul>
                <li>"Each folder in " <code>"app/"</code> " is a URL segment, and its " <code>"page.rs"</code> " renders that URL."</li>
                <li>"Every file in " <code>"styles/"</code> " is joined into one stylesheet that every page links, under a hashed URL that is cached for a year."</li>
                <li><code>"public/"</code> " is not made for you. Create it when you have static files: they are served from the root URL, and " <code>"coldforge dev"</code> " starts watching it."</li>
                <li><code>"coldforge.toml"</code> " holds the " <a href={Route::DocsConfiguration}>"settings"</a> ". The " <code>"Dockerfile"</code> " builds the app from its lockfile."</li>
            </ul>
            <p>
                <code>"app!()"</code> " includes the generated code and defines "
                <code>"router()"</code> " and the " <code>"Route"</code> " enum. With shared "
                "state, write " <code>"app!(state = crate::AppState)"</code> "."
            </p>
            {panel("src/lib.rs", "", LIB)}
            {panel("src/main.rs", "", MAIN)}

            <h2 id="problems">"If something goes wrong"</h2>
            <dl class="forge-list start-problems">
                <div>
                    <dt><code>"it requires rustc 1.100 or newer"</code></dt>
                    <dd>
                        "Your Rust is older. Run " <code>"rustup update"</code> " and install "
                        "again. Cargo also offers an older coldforge-cli that fits your Rust: "
                        "skip it, it is several releases behind these docs."
                    </dd>
                </div>
                <div>
                    <dt><code>"something is already listening on 127.0.0.1:3000"</code></dt>
                    <dd>
                        "Another program has the port. Stop it, or pick another port with "
                        <code>"PORT=3001 coldforge dev"</code> " or " <code>"port"</code>
                        " in coldforge.toml."
                    </dd>
                </div>
                <div>
                    <dt><code>"the build failed. Fix the errors and save."</code></dt>
                    <dd>
                        "The compiler's errors are above that line in the terminal, and over "
                        "the page in the browser. The last version that built keeps running "
                        "until you fix them."
                    </dd>
                </div>
            </dl>
            <p>
                "Something else? " <a href={format!("{}/issues", crate::GITHUB)}>"Open an issue"</a>
                " with the command and what it printed."
            </p>

            <h2 id="next">"Where to go next"</h2>
            <nav class="start-next">
                <a class="forge-row" href={Route::DocsRouting}>
                    <span class="forge-row-label">"Routing"</span>
                    <span>"Pages, layouts and URLs with parameters"</span>
                </a>
                <a class="forge-row" href={Route::DocsActions}>
                    <span class="forge-row-label">"Actions and forms"</span>
                    <span>"A server function a form posts to, with CSRF protection"</span>
                </a>
                <a class="forge-row" href={Route::DocsDeploying}>
                    <span class="forge-row-label">"Deploying"</span>
                    <span>"One executable with every page and file inside"</span>
                </a>
                <a class="forge-row" href={Route::DocsCli}>
                    <span class="forge-row-label">"CLI"</span>
                    <span>"Every command and its options"</span>
                </a>
            </nav>
            <p>
                "Or run the repository's hello example, with nested layouts, dynamic routes and "
                "a form. Open " <code>"http://127.0.0.1:3000/rooms/1"</code> " and send the "
                "booking form."
            </p>
            {terminal(&EXAMPLE)}
        </DocPage>
    }
}
