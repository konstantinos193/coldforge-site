//! The 0.0.4 release post.

use coldforge::prelude::*;

use crate::_components::ui::*;
use crate::highlight::Lang;
use crate::{GITHUB, Route};

/// The crates that moved a major version: crate, from, to, what it does in Coldforge.
const UPDATED: [(&str, &str, &str, &str); 6] = [
    ("sha2, hmac, chacha20poly1305", "0.10, 0.12, 0.10", "0.11, 0.13, 0.11", "CSRF tokens and session cookies"),
    ("toml", "0.9", "1.2", "Reads coldforge.toml"),
    ("tower-http", "0.6", "0.7", "Compression, panics, tracing"),
    ("base64", "0.22", "0.23", "Session cookies, CSP nonces"),
    ("notify", "8.2", "9.0", "Watches files for coldforge dev"),
    ("trybuild", "1.0.114", "1.0.126", "Compile-error tests"),
];

const UPGRADE: &str = r#"rustup update stable          # Rust 1.91 or newer
cargo install coldforge-cli --version 0.0.4 --locked
cargo add coldforge@0.0.4"#;

const RUST_VERSION: &str = r#"[package]
rust-version = "1.91""#;

#[page]
fn page() -> View {
    let post = crate::blog::post(&Route::BlogColdforge004);
    let (published, date) = post.map_or(("", ""), |post| (post.published, post.date));
    view! {
        <main class="blog">
            <article class="prose post">
                <p class="crumbs"><a href={Route::Blog}>"Blog"</a> <span>"/"</span> "Release"</p>
                <h1>"Coldforge 0.0.4: current dependencies, and answers that arrive"</h1>
                <p class="post-meta"><time datetime={published}>{date}</time></p>
                <p class="lede">
                    "A maintenance release. Every dependency is on its latest stable version, "
                    "Rust 1.91 is now the minimum, and a server answer that went out before the "
                    "request was fully read is no longer lost to a TCP reset."
                </p>

                <h2 id="lingering-close">"Answers sent early now arrive"</h2>
                <p>
                    "Some answers go out before the whole request has arrived: a "
                    <code>"431"</code> " for headers over 64 KiB, or a " <code>"413"</code>
                    " for an upload over the limit. The server then closed the connection with "
                    "the client's remaining bytes still unread. A socket closed that way sends a "
                    "TCP reset instead of a normal close, and Windows throws away an answer the "
                    "client has already received when the reset arrives. Clients saw "
                    "\"connection aborted\" instead of the status code."
                </p>
                <figure class="figure">
                    <div class="figure-visual">
                        <div class="paths">
                            <div class="flow-step">"431 Request Header Fields Too Large, sent"</div>
                            <span class="flow-line"></span>
                            <span class="fork split"></span>
                            <div class="paths-pair">
                                <div class="paths-col">
                                    <span class="paths-label">"0.0.3"</span>
                                    <div class="flow-step">"close, bytes unread"</div>
                                    <div class="flow-step">"TCP reset"</div>
                                    <div class="flow-step">"client: connection aborted"</div>
                                </div>
                                <div class="paths-col">
                                    <span class="paths-label">"0.0.4"</span>
                                    <div class="flow-step">"FIN"</div>
                                    <div class="flow-step">"read and discard, 2 s or 1 MiB at most"</div>
                                    <div class="flow-step accent">"client: 431"</div>
                                </div>
                            </div>
                        </div>
                    </div>
                    <figcaption>"The same oversized request before and after. The server now finishes its side, lets the client finish sending, and only then closes."</figcaption>
                </figure>
                <p>
                    "Every accepted connection, plain HTTP and HTTPS alike, now closes the way "
                    "nginx calls a lingering close. After the answer, the server sends its FIN, "
                    "then reads and discards whatever the client still sends until the client "
                    "closes, and only then closes the socket."
                </p>
                <ul class="facts">
                    <li><strong class="accent">"2 s"</strong><span>"the most the server keeps reading after its answer"</span></li>
                    <li><strong class="accent">"1 MiB"</strong><span>"the most it reads and discards"</span></li>
                    <li><strong>"12 s"</strong><span>"the longest a silent client can hold a connection slot, up from 10 s"</span></li>
                    <li><strong>"5 of 5"</strong><span>"runs the new test failed without the change"</span></li>
                </ul>
                <ul>
                    <li>"It is bounded: 2 seconds and 1 MiB at most."</li>
                    <li>"The connection keeps its slot until it closes, so the connection limit still counts every open socket. A silent client can hold a slot for 12 seconds instead of 10."</li>
                    <li>"CI caught it on Windows. Run under load locally, the " <code>"431"</code> " test failed 10 times in 240 before the fix and 0 times in 480 after. A new test sends a 256 KiB head, pauses, then reads, and must get the " <code>"431"</code> ". It failed 5 times out of 5 without the change."</li>
                </ul>

                <h2 id="dependencies">"Every dependency on its latest release"</h2>
                <p>
                    "These crates moved a major version. Pre-releases stay out: rustls 0.24 and "
                    "multer 4 are not stable yet."
                </p>
                <div class="table">
                    <table>
                        <thead><tr><th>"Crate"</th><th>"From"</th><th>"To"</th><th>"Used for"</th></tr></thead>
                        <tbody>
                            {UPDATED.iter().map(|(name, from, to, used)| view! {
                                <tr><td><code>{*name}</code></td><td>{*from}</td><td>{*to}</td><td>{*used}</td></tr>
                            }).collect::<Vec<_>>()}
                        </tbody>
                    </table>
                </div>
                <p>
                    "The cryptography crates changed their API, not their output. "
                    "Sessions and CSRF tokens made by 0.0.3 still work after the upgrade: new "
                    "tests pin the keys, the token tags and a sealed session cookie to the "
                    "exact bytes the old versions produced, so nobody is signed out by the update."
                </p>

                <figure class="figure">
                    <div class="figure-visual">
                        <div class="pinned">
                            <div class="pinned-row">
                                <span class="paths-label">"the keys"</span>
                                <div class="flow-step">"bytes from 0.0.3"</div>
                                <span class="pinned-eq">"="</span>
                                <div class="flow-step accent">"bytes from 0.0.4"</div>
                            </div>
                            <div class="pinned-row">
                                <span class="paths-label">"the CSRF token tags"</span>
                                <div class="flow-step">"bytes from 0.0.3"</div>
                                <span class="pinned-eq">"="</span>
                                <div class="flow-step accent">"bytes from 0.0.4"</div>
                            </div>
                            <div class="pinned-row">
                                <span class="paths-label">"a sealed session cookie"</span>
                                <div class="flow-step">"bytes from 0.0.3"</div>
                                <span class="pinned-eq">"="</span>
                                <div class="flow-step accent">"bytes from 0.0.4"</div>
                            </div>
                        </div>
                    </div>
                    <figcaption>"What the new tests pin. Each one holds the output of the new crate versions to the exact bytes the old versions produced, so a session made before the upgrade still opens after it."</figcaption>
                </figure>

                <h2 id="rust-1-91">"Rust 1.91 or newer"</h2>
                <p>
                    "notify 9, which " <code>"coldforge dev"</code> " uses to watch your files, "
                    "needs Rust 1.91, and several others need 1.88. The minimum moves from 1.86 "
                    "to 1.91. Projects made by " <code>"coldforge new"</code> " now say so in "
                    "their manifest:"
                </p>
                <Code lang={Lang::Toml} file="Cargo.toml" code={RUST_VERSION} />

                <h2 id="crates-io">"Links on crates.io"</h2>
                <p>
                    "The crates went up before this website existed, so their crates.io pages "
                    "linked only the repository. From 0.0.4, each one links "
                    <a href={Route::Home}>"coldforge.app"</a>
                    " as its homepage and its API reference on docs.rs as its documentation. "
                    "The CLI links its " <a href={Route::DocsCli}>"guide page"</a> " instead."
                </p>

                <h2 id="upgrade">"Upgrade to 0.0.4"</h2>
                <Code lang={Lang::Shell} file="Terminal" code={UPGRADE} />
                <p>"Apart from the Rust version, nothing in Coldforge's API changed, so your app needs no code changes. Coldforge is pre-alpha: expect breaking changes before 0.1."</p>
                <h2 id="read-more">"Read more"</h2>
                <ul>
                    <li><a href={format!("{GITHUB}/pull/32")}>"Dependencies and the lingering close (#32)"</a></li>
                    <li><a href={format!("{GITHUB}/pull/34")}>"crates.io links (#34)"</a></li>
                    <li><a href={Route::DocsDeploying}>"Deploying, in the docs"</a></li>
                    <li><a href={Route::BlogColdforge003}>"The 0.0.3 release: Rust islands call server actions"</a></li>
                    <li><a href={Route::Roadmap}>"What comes next, on the roadmap"</a></li>
                </ul>
            </article>
        </main>
    }
}
