use coldforge::prelude::*;

use crate::Route;
use crate::_components::ui::*;
use crate::highlight::Lang;

const TOC: &[(&str, &str)] = &[
    ("environment", "coldforge.toml and the environment"),
    ("secret", "COLDFORGE_SECRET"),
    ("address", "HOST and PORT"),
    ("production", "Production mode"),
    ("styles", "Styles and Tailwind"),
    ("state", "Application state"),
    ("database", "A database"),
];

const TOML: &str = "[server]
host = \"127.0.0.1\"
port = 3000
mode = \"development\"
shutdown_timeout_seconds = 30
request_timeout_seconds = 60
max_concurrent_requests = 64
max_upload_bytes = 10485760
streaming = \"out-of-order\"   # or \"in-order\", for readers without JavaScript
# url = \"https://example.com\"

[rate_limit]
action_burst = 20
action_per_second = 1.0
handler_burst = 0
handler_per_second = 1.0

[links]
prefetch = \"moderate\"
exclude = []
transitions = false

# [mail]
# from = \"My app <hello@example.com>\"";

/// Name, default and meaning. Each has a setting of the same meaning in coldforge.toml, except
/// the secret, the TLS files, the trusted proxies, the SMTP server, the Tailwind binary, Redis and prerendering.
const VARIABLES: [(&str, &str, &str); 25] = [
    ("HOST", "127.0.0.1", "The address to listen on. Use 0.0.0.0 to accept outside connections."),
    ("PORT", "3000", "The port to listen on."),
    ("COLDFORGE_SECRET", "random per process", "Signs CSRF tokens and encrypts sessions. At least 32 characters."),
    ("COLDFORGE_ENV", "development", "Set it to production to switch production mode on."),
    ("COLDFORGE_SHUTDOWN_TIMEOUT", "30", "Seconds to wait for running requests when the server stops."),
    ("COLDFORGE_REQUEST_TIMEOUT", "60", "Seconds an async handler may take in production before the answer is 504."),
    ("COLDFORGE_MAX_CONCURRENT_REQUESTS", "64", "Requests handled at once in production. More are answered 503."),
    ("COLDFORGE_MAX_UPLOAD_BYTES", "10485760", "The most a file upload may hold, all its fields together. A larger one is refused with 413."),
    ("COLDFORGE_STREAMING", "out-of-order", "How <Await> blocks are sent. in-order writes each in place, in page order, without a script."),
    ("COLDFORGE_ACTION_BURST", "20", "Action posts a visitor may send at once. 0 turns the action limit off."),
    ("COLDFORGE_ACTION_PER_SECOND", "1.0", "Action posts per second a visitor gets back."),
    ("COLDFORGE_HANDLER_BURST", "0", "Requests to route.rs handlers a visitor may send at once. 0, the default, is no limit."),
    ("COLDFORGE_HANDLER_PER_SECOND", "1.0", "Handler requests per second a visitor gets back."),
    ("COLDFORGE_PREFETCH", "moderate", "How early the browser fetches the page behind a link: off, conservative, moderate or eager."),
    ("COLDFORGE_PAGE_TRANSITIONS", "false", "Cross-fade from one page to the next."),
    ("COLDFORGE_URL", "http://HOST:PORT", "The app's own address, which links in emails start with. Required in production with email."),
    ("COLDFORGE_MAIL_FROM", "a local address", "Who emails are from. Required in production with email."),
    ("COLDFORGE_SMTP_URL", "unset", "The server to send email through, as smtps://user:password@host. Only from the environment."),
    ("COLDFORGE_REDIS_URL", "unset", "With the redis feature: share the page cache, shared_cached values and revalidate_tag across instances."),
    ("COLDFORGE_REDIS_PREFIX", "cf:", "What every Redis key starts with, so apps can share one Redis."),
    ("COLDFORGE_PRERENDER", "unset", "A folder: render the static pages into it as HTML files, with every embedded file, then exit."),
    ("COLDFORGE_TLS_CERT, COLDFORGE_TLS_KEY", "unset", "Serve HTTPS directly, with the tls feature. Both or neither."),
    ("COLDFORGE_TRUSTED_PROXIES", "none", "IP addresses and ranges whose X-Forwarded-For is believed."),
    ("COLDFORGE_TAILWIND", "found on PATH", "The Tailwind standalone CLI, when a stylesheet imports Tailwind."),
    ("COLDFORGE_SKIP_ISLANDS", "unset", "Set to any value, such as 1, to build without compiling islands to WebAssembly."),
];

const TAILWIND: &str = "@import \"tailwindcss\";";

const TAILWIND_PATH: &str = "[styles]
tailwind = \"tools/tailwindcss\"";

const NEW_DB: &str = "coldforge new my-app --db sqlite   # or --db postgres";

const MIGRATION: &str = "-- Each file runs once, in name order, at startup.
CREATE TABLE notes (
    id INTEGER PRIMARY KEY,
    body TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);";

const DB_MAIN: &str = r#"#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let state = AppState { db: db::connect().await? };
    coldforge::serve(my_app::router().with_state(state)).await?;
    Ok(())
}"#;

const SECRET: &str = "# Generate one, then keep it in your secret store
openssl rand -hex 32

COLDFORGE_SECRET=<64 hex characters> ./my-app";

const ADDRESS: &str = "HOST=0.0.0.0 PORT=8080 ./my-app";

const STATE: &str = r#"#[derive(Clone)]
pub struct AppState {
    pub db: Db,
}

coldforge::app!(state = crate::AppState);

// src/main.rs
#[tokio::main]
async fn main() -> std::io::Result<()> {
    let state = AppState { db: Db::connect(&std::env::var("DATABASE_URL").unwrap()).await };
    coldforge::serve(my_app::router().with_state(state)).await
}"#;

#[page(static)]
fn page() -> View {
    view! {
        <DocPage section="Going to production" title="Configuration" toc={TOC}
            prev={Some((Route::DocsTesting, "Testing"))}
            next={Some((Route::DocsDeploying, "Deploying"))}>
            <p class="lede">
                "Coldforge reads a coldforge.toml file when there is one, and environment "
                "variables, which win. Everything else is your own code, passed in as "
                "application state."
            </p>

            <h2 id="environment">"coldforge.toml and the environment"</h2>
            <p>
                <code>"coldforge::serve"</code> " reads " <code>"coldforge.toml"</code> " from the "
                "folder it runs in, if the file is there. " <code>"coldforge new"</code> " writes "
                "one. These are the settings and their defaults:"
            </p>
            <Code lang={Lang::Toml} file="coldforge.toml" code={TOML} />
            <p>
                "Each can also come from an environment variable, which overrides the file. "
                "Restart " <code>"coldforge dev"</code> " after changing the listen address."
            </p>
            <p id="rate-limits">
                <code>"[rate_limit]"</code> " counts per visitor (per " <code>"/64"</code>
                " for IPv6). Over the limit, a request answers " <code>"429"</code> " with "
                <code>"Retry-After"</code> " before its body is read. " <code>"route.rs"</code>
                " handlers are not limited unless " <code>"handler_burst"</code> " is above 0. "
                "Each instance counts on its own. Behind a proxy, set "
                <code>"COLDFORGE_TRUSTED_PROXIES"</code> ", or every visitor counts as the proxy."
            </p>
            <div class="table">
                <table>
                    <thead><tr><th>"Name"</th><th>"Default"</th><th>"Meaning"</th></tr></thead>
                    <tbody>
                        {VARIABLES.iter().map(|(name, default, meaning)| view! {
                            <tr><td><code>{*name}</code></td><td>{*default}</td><td>{*meaning}</td></tr>
                        }).collect::<Vec<_>>()}
                    </tbody>
                </table>
            </div>

            <h2 id="secret">"COLDFORGE_SECRET"</h2>
            <p>
                "Every form carries a CSRF token signed with this secret, and "
                <a href={format!("{}#how", Route::DocsSessions)}>"session cookies"</a>
                " are encrypted with a key derived from it. Set it in production, and use the same "
                "value on every instance behind a load balancer. Changing it signs everyone out."
            </p>
            <Code lang={Lang::Shell} file="Terminal" code={SECRET} />
            <ul>
                <li>"Not set: a random key is made when the server starts. Forms rendered before a restart, or by another instance, are refused, and sessions are lost on restart."</li>
                <li>"Shorter than 32 bytes: the server refuses to start and says why, in development too."</li>
                <li>"No randomness available from the system: every action is refused. Protection fails closed, never open."</li>
            </ul>

            <h2 id="address">"HOST and PORT"</h2>
            <p>
                <code>"coldforge::serve"</code> " listens on " <code>"HOST:PORT"</code>
                ". The default only accepts connections from the same machine."
            </p>
            <Code lang={Lang::Shell} file="Terminal" code={ADDRESS} />

            <h2 id="production">"Production mode"</h2>
            <p>
                "With " <code>"COLDFORGE_ENV=production"</code> " (the generated Dockerfile sets it), "
                "the server refuses to start without a " <code>"COLDFORGE_SECRET"</code>
                " of 32 or more characters, marks its cookies " <code>"Secure"</code>
                " and hides the development indicator. It also limits concurrent requests "
                "(503 when every slot is busy) and gives async handlers a deadline (504)."
            </p>
            <p>
                <code>"GET /_cf/health"</code> " answers 200 and is the liveness probe. It does not "
                "depend on your middleware or on the concurrency limit. Add your own endpoint for "
                "readiness checks such as the database. The " <code>"/_cf"</code>
                " folder is reserved for Coldforge's own endpoints and files."
            </p>

            <h2 id="styles">"Styles and Tailwind"</h2>
            <p>
                "Put CSS in " <code>"styles/"</code> " next to " <code>"app/"</code> ". Every "
                <code>".css"</code> " file in it is joined, in path order, into one stylesheet at "
                <code>"/_cf/styles.<hash>.css"</code> ", which every page links. The URL changes "
                "with the CSS, so it is cached for a year. Name files " <code>"00-reset.css"</code>
                " and " <code>"10-layout.css"</code> " to order them. A page can add more with "
                <code>"Metadata::new().stylesheet(\"/rooms.css\")"</code> "."
            </p>
            <p>
                "The bundle is served from " <code>"/_cf/"</code> ", so relative URLs in it are "
                "rewritten as if " <code>"styles/"</code> " were the site root. In "
                <code>"styles/pages/card.css"</code> ", " <code>"url(../images/card.png)"</code>
                " becomes " <code>"/images/card.png"</code> ", the file at "
                <code>"public/images/card.png"</code> ". A URL that starts with " <code>"/"</code>
                ", has a scheme such as " <code>"https:"</code> " or " <code>"data:"</code>
                ", or is only a " <code>"#fragment"</code> " is left as it is."
            </p>
            <p>
                "Browsers only read " <code>"@import"</code> " before every other rule, so the "
                "imports at the top of each file move to the top of the bundle, in file order. "
                "A relative " <code>"@import"</code> " is a build error: every file in "
                <code>"styles/"</code> " is in the bundle already, and a file in "
                <code>"public/"</code> " is imported from the site root, like "
                <code>"@import \"/print.css\";"</code> ". A Tailwind directive inside a CSS "
                "comment does not count."
            </p>
            <p>
                "A stylesheet that imports Tailwind is compiled at build time by Tailwind's "
                "standalone CLI, with no Node. Its output takes the file's place in the bundle, "
                "minified in release builds."
            </p>
            <Code lang={Lang::Plain} file="styles/app.css" code={TAILWIND} />
            <Code lang={Lang::Toml} file="coldforge.toml" code={TAILWIND_PATH} />
            <ul>
                <li>"Coldforge never downloads the CLI. It looks for it in " <code>"COLDFORGE_TAILWIND"</code> ", then in " <code>"[styles] tailwind"</code> " in " <code>"coldforge.toml"</code> ", then on " <code>"PATH"</code> ". A missing binary fails the build and says where to get it."</li>
                <li>"The CLI runs from the project root, so Tailwind 4 finds class names in " <code>"app/"</code> " and the rest of the project. Changing a file under " <code>"app/"</code> ", " <code>"src/"</code> " or " <code>"styles/"</code> " rebuilds it, and so does " <code>"coldforge dev"</code> "."</li>
                <li>"Projects without a Tailwind stylesheet never need the binary, and the production binary stays one file with the CSS inside."</li>
            </ul>

            <h2 id="state">"Application state"</h2>
            <p>
                "Database pools, API clients and settings go in your own state type. Name it in "
                <code>"app!"</code> ", build it in main, and read it in any page, layout, action "
                "or handler with " <code>"State<AppState>"</code> ". Because it is passed in, "
                <a href={format!("{}#pages", Route::DocsTesting)}>"a test can pass its own"</a> "."
            </p>
            <Code file="src/lib.rs" code={STATE} />

            <h2 id="database">"A database"</h2>
            <p>
                "The settings above also cover " <a href={Route::DocsLinks}>"how early links are fetched"</a>
                " and " <a href={format!("{}#email", Route::DocsJobs)}>"sending email"</a> "."
            </p>
            <p>
                "For SQLite, let the generator write the setup. The project gets "
                <code>"sqlx"</code> ", pinned to an exact version, a " <code>"migrations/"</code>
                " folder, and the connection pool in " <code>"AppState"</code> "."
            </p>
            <Code lang={Lang::Shell} file="Terminal" code={NEW_DB} />
            <Code lang={Lang::Plain} file="migrations/0001_create_notes.sql" code={MIGRATION} />
            <Code file="src/main.rs" code={DB_MAIN} />
            <ul>
                <li><code>"db::connect()"</code> " opens the file named by " <code>"DATABASE_URL"</code> " (by default " <code>"data/app.db"</code> ", created when missing), then applies the migrations that have not run yet."</li>
                <li>"The migrations are embedded in the binary, so a deployed app needs no " <code>"migrations/"</code> " folder. Add a change as " <code>"0002_something.sql"</code> " and never edit a file that has run."</li>
                <li>"Queries are checked at run time, so building needs no " <code>"DATABASE_URL"</code> ". The page reads a table, and an " <a href={Route::DocsActions}>"action"</a> " writes it with bound parameters, never by joining text into SQL."</li>
                <li><code>"data/"</code> " is ignored by git and Docker, and the Dockerfile declares a " <code>"/data"</code> " volume to keep the file."</li>
            </ul>
        </DocPage>
    }
}
