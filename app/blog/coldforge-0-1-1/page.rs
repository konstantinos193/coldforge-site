//! The 0.1.1 release post.

use coldforge::prelude::*;

use crate::_components::ui::*;
use crate::highlight::Lang;
use crate::{GITHUB, Route};

const START: &str = r#"cargo install coldforge-cli --version 0.1.1 --locked
coldforge new my-app --db postgres --auth   # or --db sqlite
cd my-app
coldforge dev"#;

const GUARD: &str = r#"#[guard]
fn guard(_user: User) {}"#;

const LIVE: &str = r#"<Live tags=["rooms"]>
    <ul>{rooms.iter().map(|room| view! { <li>{&room.name}</li> }).collect::<Vec<_>>()}</ul>
</Live>"#;

const JOB: &str = r#"let mut tx = state.db.begin().await?;
save_order(&mut tx, &order).await?;
jobs::enqueue(&mut tx, &SendReceipt { order: order.id }).await?;
tx.commit().await?;"#;

const VALIDATE: &str = r#"#[derive(Deserialize, Validate)]
struct BookingForm {
    #[validate(required, message = "Tell us your name")]
    name: String,
    #[validate(range(min = 1, max = 14))]
    nights: u8,
}

// In the form: the same rules, as HTML attributes
<input {..form.input("nights")} />"#;

const UPGRADE: &str = r#"cargo install coldforge-cli --version 0.1.1 --locked
cargo update"#;

#[page]
fn page() -> View {
    let post = crate::blog::post(&Route::BlogColdforge011);
    let (published, date) = post.map_or(("", ""), |post| (post.published, post.date));
    view! {
        <main class="blog">
            <article class="prose post">
                <p class="crumbs"><a href={Route::Blog}>"Blog"</a> <span>"/"</span> "Release"</p>
                <h1>"Coldforge 0.1.1: accounts in one command"</h1>
                <p class="post-meta"><time datetime={published}>{date}</time></p>
                <p class="lede">
                    "One command now gives a new app sign-up, email confirmation, sign-in and "
                    "password reset. The release also brings pages that update by themselves, "
                    "background jobs, email, and form rules you write once."
                </p>

                <h2 id="accounts">"Accounts"</h2>
                <Code lang={Lang::Shell} file="Terminal" code={START} />
                <p>
                    "The pages are files in your project, yours to change, and they work with "
                    "JavaScript off. People sign up with their address and choose a password with "
                    "the link they are sent, so every address is confirmed before the first "
                    "sign-in. While you develop, that email shows at " <code>"/_cf/mail"</code>
                    " and goes nowhere."
                </p>
                <p>"To keep a folder private, put a " <code>"guard.rs"</code> " in it. It covers every page, handler and action below:"</p>
                <Code file="app/account/guard.rs" code={GUARD} />
                <p>
                    "No form says whether an address has an account. Passwords are kept as Argon2id "
                    "hashes, and a new password ends every session. "
                    <a href={Route::DocsAccounts}>"What else it decides for you"</a>
                    ". Passkeys and signing in with another provider are not in it yet."
                </p>

                <h2 id="live">"Live pages"</h2>
                <p>"Put a list in " <code>"<Live>"</code> ", and every open page showing it updates when an action revalidates the tag:"</p>
                <Code code={LIVE} />
                <p>
                    "You write no code for the browser. Each browser asks for its own page again, so "
                    "nobody sees what the page would not show them. With Redis it works across "
                    "instances. " <a href={Route::DocsLive}>"How live pages work"</a> "."
                </p>

                <h2 id="jobs">"Jobs and email"</h2>
                <p>
                    "A job runs after the page has answered, and is tried again when it fails. It is "
                    "saved in your own SQLite or PostgreSQL database, in the same transaction as the "
                    "rest, so there is no queue server to run:"
                </p>
                <Code code={JOB} />
                <p>
                    "Emails are written with " <code>"view!"</code> ", like pages. "
                    <a href={Route::DocsJobs}>"Jobs, schedules and email"</a> "."
                </p>

                <h2 id="forms">"Form rules, once"</h2>
                <p>"State the rules on the struct. The browser checks them first, and the server always checks them again:"</p>
                <Code code={VALIDATE} />
                <p>
                    "Messages can be reworded or translated. Large uploads now wait on disk and not in "
                    "memory, and an action can set its own limit. "
                    <a href={format!("{}#validation", Route::DocsActions)}>"Every rule"</a> "."
                </p>

                <h2 id="links">"Faster links"</h2>
                <p>
                    "In Chrome, Edge and other Chromium browsers, resting the pointer on a link fetches "
                    "its page. With a server 80 ms away, the median time to show the next page of a docs "
                    "site went from 240 to 156 ms. It is on by default and adds no script. If "
                    "viewing a page changes something, such as a counter, "
                    <a href={format!("{}#leave-out", Route::DocsLinks)}>"leave its links out"</a> "."
                </p>

                <h2 id="smaller-changes">"Smaller changes"</h2>
                <ul>
                    <li><a href={format!("{}#install", Route::DocsCli)}>"The coldforge command, ready to run"</a> " for Linux, Windows and macOS, with no compiling."</li>
                    <li>"New projects rebuild faster: a code edit took about 2.8 seconds on our Windows test machine, down from 4.1 to 4.7."</li>
                    <li><code>"coldforge new --db postgres"</code> ", next to " <code>"--db sqlite"</code> "."</li>
                    <li><a href={format!("{GITHUB}/pull/137")}>"11 issues fixed"</a> ", #125 to #136."</li>
                </ul>

                <h2 id="upgrade">"Upgrade from 0.1.0"</h2>
                <Code lang={Lang::Shell} file="Terminal" code={UPGRADE} />
                <p>
                    "Apps on 0.1.0 need no code changes. Two things work differently without you asking: "
                    "links are fetched ahead (" <code>"prefetch = \"off\""</code> " under "
                    <code>"[links]"</code> " stops it), and uploads past 512 KB use the system's folder "
                    "for temporary files."
                </p>

                <h2 id="read-more">"Read more"</h2>
                <ul>
                    <li><a href={Route::Docs}>"Install Coldforge and build a first page"</a></li>
                    <li><a href={format!("{GITHUB}/releases/tag/v0.1.1")}>"The full release notes"</a></li>
                    <li><a href={Route::BlogColdforge010}>"The 0.1.0 release: an API you can build on"</a></li>
                    <li><a href={Route::Roadmap}>"What comes next, on the roadmap"</a></li>
                </ul>
            </article>
        </main>
    }
}
