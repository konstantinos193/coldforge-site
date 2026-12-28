use coldforge::prelude::*;

use crate::Route;
use crate::_components::ui::*;
use crate::highlight::Lang;

const TOC: &[(&str, &str)] = &[
    ("install", "Install"),
    ("new", "coldforge new"),
    ("new-flags", "Flags for new"),
    ("dev", "coldforge dev"),
    ("build", "coldforge build"),
    ("start", "coldforge start"),
    ("routes", "coldforge routes"),
    ("binaries", "Several binaries"),
];

const INSTALL: [Run; 1] = [("cargo install coldforge-cli", "")];

/// Without compiling: one static file, from the GitHub release.
const INSTALL_BINARY: &str = "# Linux: the finished command, into cargo's bin folder
name=coldforge-x86_64-unknown-linux-musl
curl -fsSL https://github.com/konstantinos193/coldforge/releases/latest/download/$name.tar.gz \\
  | tar -xz --strip-components 1 -C ~/.cargo/bin $name/coldforge

# Any system, with cargo-binstall
cargo binstall coldforge-cli";

const NEW: &str = "coldforge new my-app

# With a Rust island, an npm component, a database, or any mix:
coldforge new my-app --islands
coldforge new my-app --js
coldforge new my-app --db sqlite
coldforge new my-app --db postgres
coldforge new my-app --islands --js --db sqlite

# With accounts: sign up, sign in, reset a password
coldforge new my-app --db postgres --auth

# Against a local checkout of Coldforge instead of crates.io:
coldforge new my-app --coldforge-path ../coldforge/crates/coldforge

# What a command takes:
coldforge new --help";

/// From a real run on a new project: the first build, an edit to the h1, then a new page.
const DEV: [Run; 1] = [(
    "coldforge dev",
    "coldforge dev: watching app/, src/ and public/ in /home/me/my-app
coldforge dev: building...
coldforge dev: ready on http://127.0.0.1:3000 in 175.7s
coldforge dev: app/page.rs changed: markup updated without a rebuild (1 views differ from the build, 9 ms)
coldforge dev: app/about and 2 more changed
coldforge dev: building...
coldforge dev: ready on http://127.0.0.1:3000 in 10.3s",
)];

const BUILD: [Run; 1] = [(
    "coldforge build --prerender dist",
    "npm chunk                 size     gzipped
./js/Chart.jsx        451.6 KB    134.4 KB
framework              13.0 KB      5.5 KB
loader                  1.7 KB      1.0 KB
coldforge: built /home/me/my-app/target/release/my-app
coldforge: exported 3 pages and 9 files to /home/me/my-app/dist",
)];

const START: [Run; 1] = [("PORT=8080 coldforge start", "")];

const BIN: [Run; 2] = [
    ("coldforge dev --bin site", ""),
    ("coldforge build . --bin site", ""),
];

const ROUTES: [Run; 1] = [(
    "coldforge routes",
    "METHOD  PATH  SOURCE
GET, HEAD  /  app/page.rs
error  /*  app/error.rs
not_found  /*  app/not_found.rs
POST  /_cf/action/3de323734bba96e4  app/rooms/[id]/page.rs
GET  /api/health  app/api/health/route.rs
GET, HEAD  /rooms  app/rooms/page.rs
not_found  /rooms/*  app/rooms/not_found.rs
GET, HEAD  /rooms/{id}  app/rooms/[id]/page.rs",
)];

#[page(static)]
fn page() -> View {
    view! {
        <DocPage section="Reference" title="CLI" toc={TOC}
            prev={Some((Route::DocsDeploying, "Deploying"))}
            next={Some((Route::Roadmap, "Roadmap"))}>
            <p class="lede">
                "The " <code>"coldforge"</code> " command creates, runs and builds projects. Every "
                "command except new takes an optional project folder, by default the current one. "
                "Apps listen on " <code>"HOST:PORT"</code> ", by default 127.0.0.1:3000. "
                <code>"--help"</code> " or " <code>"-h"</code> " after any command prints what it "
                "takes, without opening a project."
            </p>

            <h2 id="install">"Install"</h2>
            {terminal(&INSTALL)}
            <p>
                "That compiles it. Each " <a href={format!("{}/releases", crate::GITHUB)}>"release"</a>
                " also has it ready to run for Linux, Windows and macOS, on Intel and ARM (Windows: "
                "Intel only), with a " <code>".sha256"</code> " file next to each:"
            </p>
            <Code lang={Lang::Shell} file="Terminal" code={INSTALL_BINARY} />

            <h2 id="new">"coldforge new"</h2>
            <p>
                "Creates a project in a new folder, named after the folder. The project compiles "
                "and runs as generated. It depends on Coldforge from crates.io at the command's own "
                "version, on the GitHub repository with " <code>"--git"</code> ", or on a local "
                "checkout with " <code>"--coldforge-path"</code> ", never both. It refuses a folder that is "
                "not empty, and a name that is a Rust keyword, such as " <code>"gen"</code> "."
            </p>
            <Code lang={Lang::Shell} file="Terminal" code={NEW} />
            <p>
                "Every project gets an " <code>"app/"</code> " folder with a page, a layout and a "
                <code>"not_found.rs"</code> ", a " <code>"styles/app.css"</code> ", a "
                <code>"coldforge.toml"</code> " and a distroless " <code>"Dockerfile"</code> "."
            </p>

            <h3 id="new-flags">"Islands, npm, databases, accounts and Tailwind"</h3>
            <ul>
                <li><code>"--islands"</code> " adds an " <code>"islands/"</code> " crate with a " <code>"Counter"</code> " that the home page renders, and sets up the build with the " <code>"build-islands"</code> " feature. The Dockerfile adds the wasm target. The command prints the " <code>"rustup target add wasm32-unknown-unknown"</code> " line to run once. See " <a href={Route::DocsIslands}>"Islands"</a> "."</li>
                <li><code>"--db sqlite"</code> " adds " <code>"sqlx"</code> " (an exact version, with runtime-checked queries), a " <code>"migrations/"</code> " folder that runs at startup, the connection pool in " <code>"AppState"</code> ", a page that reads a table and an action that writes it. See " <a href={format!("{}#database", Route::DocsConfiguration)}>"Configuration"</a> "."</li>
                <li><code>"--db postgres"</code> " gives the same project for a PostgreSQL server, named by " <code>"DATABASE_URL"</code> "."</li>
                <li><code>"--auth"</code> ", next to either database, adds the pages, tables and emails for accounts. See " <a href={Route::DocsAccounts}>"Accounts and guards"</a> "."</li>
                <li><code>"--js"</code> " adds a " <code>"package.json"</code> " (Preact and esbuild, at exact versions) and a " <code>"js/Hello.jsx"</code> " that the home page mounts with " <code>"<JsIsland>"</code> ". The command prints the " <code>"npm install"</code> " line to run once. Node is needed to build only: the Dockerfile runs " <code>"npm ci"</code> " in a stage of its own, so the final image has no Node. See " <a href={Route::DocsNpm}>"npm components"</a> "."</li>
                <li>"The flags combine. With " <code>"--islands"</code> " and " <code>"--db sqlite"</code> " together, the notes page also shows the counter."</li>
                <li>"Tailwind is not a flag. Put " <code>"@import \"tailwindcss\";"</code> " in a stylesheet under " <code>"styles/"</code> ", and Coldforge compiles it with Tailwind's standalone CLI, with no Node. See " <a href={format!("{}#styles", Route::DocsConfiguration)}>"Styles and Tailwind"</a> "."</li>
            </ul>

            <h2 id="dev">"coldforge dev"</h2>
            <p>
                "Builds and runs the app, then watches app/, src/, public/, styles/, islands/, "
                "migrations/, js/, Cargo.toml, coldforge.toml, build.rs, package.json and the npm "
                "lockfile. On save it rebuilds, restarts "
                "the server and reloads every open tab. A folder created while it runs, such as a "
                "first public/, is watched from then on."
            </p>
            <p>
                "When a save changes only the HTML inside " <code>"view!"</code> "s of app/ or "
                "src/ (text, tags, static attributes, a component's children), the running app "
                "takes the new HTML without a rebuild and the tab reloads, in a fraction of a "
                "second. Any change to Rust code, a new file, or islands/ rebuilds as before."
            </p>
            {terminal(&DEV)}
            <ul>
                <li>"A failed build shows the compiler's errors over the page and keeps the last good version running."</li>
                <li>"Reload works through server-sent events from the dev command itself, so tabs stay connected while the app restarts."</li>
                <li>"The reload script is only added under coldforge dev. Release builds never contain it."</li>
                <li>"A new port in coldforge.toml moves the app on the next rebuild. If the new address is bad or taken, the app keeps running where it was. A new host needs coldforge dev to be started again."</li>
            </ul>

            <h2 id="build">"coldforge build"</h2>
            <p>
                "Builds the release binary and prints its path. Pages, styles and public/ files "
                "are all inside it. See " <a href={Route::DocsDeploying}>"Deploying"</a> ". "
                "With " <a href={format!("{}#size", Route::DocsNpm)}>"components from npm"</a>
                ", it prints what each costs a page, gzipped. "
                <code>"--prerender <dir>"</code> " also writes the static pages and files to a "
                "folder; see " <a href={format!("{}#export", Route::DocsStreaming)}>"A folder of HTML"</a> "."
            </p>
            {terminal(&BUILD)}

            <h2 id="start">"coldforge start"</h2>
            <p>"Builds the release binary if anything changed, then runs it."</p>
            {terminal(&START)}

            <h2 id="routes">"coldforge routes"</h2>
            <p>
                "Prints every URL the app answers: pages, handlers from route.rs, and the stable "
                "URL of each server action, with the file each one comes from. The "
                <code>"error.rs"</code> ", " <code>"not_found.rs"</code> " and "
                <code>"loading.rs"</code> " pages are listed too, "
                "each with the URLs it covers: " <code>"/rooms/*"</code> " is everything under "
                <code>"/rooms/"</code> " that no route takes."
            </p>
            {terminal(&ROUTES)}
            <p>
                "A handler in route.rs under " <code>"#[cfg(...)]"</code> " is mounted under the same "
                "condition, and the listing shows it next to the method."
            </p>

            <h2 id="binaries">"Several binaries"</h2>
            <p>
                "When the package has more than one binary, such as the server and an admin tool "
                "in " <code>"src/bin/"</code> ", " <code>"dev"</code> ", " <code>"build"</code>
                " and " <code>"start"</code> " run the one named by " <code>"--bin"</code>
                ", or else Cargo's " <code>"default-run"</code> " under " <code>"[package]"</code>
                ". With neither, they stop and list the binaries."
            </p>
            {terminal(&BIN)}
        </DocPage>
    }
}
