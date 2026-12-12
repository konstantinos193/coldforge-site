//! The 0.0.3 release post.

use coldforge::prelude::*;

use crate::_components::ui::*;
use crate::highlight::Lang;
use crate::{GITHUB, Route};

const LOAD: &str = r#"#[island(load = "visible")]
pub fn Comments(post: u32) -> View {
    // Hydrates when it scrolls within 200 px of the screen.
}"#;

const STUB: &str = r#"#[derive(Serialize, Deserialize)]
pub struct BookingForm { pub room: u32, pub name: String, pub nights: String }

pub const REQUEST_BOOKING: ServerAction<BookingForm> = ServerAction::new("request_booking");"#;

const ACTION: &str = r#"#[action(client = my_islands::REQUEST_BOOKING)]
async fn request_booking(
    State(state): State<AppState>,
    session: Session,
    Form(form): Form<BookingForm>,
) -> Result<Redirect> {
    let request = state.check_booking(&form)?; // field errors if invalid
    session.flash("notice", format!("Thanks {}, we got your request.", request.name));
    state.request_booking(request);
    Ok(Redirect::back())
}"#;

const CALL: &str = r#"spawn(async move {
    match REQUEST_BOOKING.call(&form).await {
        Ok(done) => notice.set(done.flash("notice").map(str::to_owned)),
        Err(CallError::Invalid(errors)) => {
            name_error.set(errors.error("name").map(str::to_owned));
        }
        Err(error) => message.set(Some(error.to_string())),
    }
});"#;

/// When each load mode starts its island: the mode, what starts it, and where on the timeline.
const HYDRATION: [(&str, &str, u8); 4] = [
    ("\"now\"", "page load", 14),
    ("\"idle\"", "browser idle", 38),
    ("\"visible\"", "200 px from view", 62),
    ("\"interaction\"", "first hover", 86),
];

const UPGRADE: &str = r#"cargo install coldforge-cli --version 0.0.3 --locked
cargo add coldforge@0.0.3"#;

#[page]
fn page() -> View {
    let post = crate::blog::post(&Route::BlogColdforge003);
    let (published, date) = post.map_or(("", ""), |post| (post.published, post.date));
    view! {
        <main class="blog">
            <article class="prose post">
                <p class="crumbs"><a href={Route::Blog}>"Blog"</a> <span>"/"</span> "Release"</p>
                <h1>"Coldforge 0.0.3: Rust islands call server actions"</h1>
                <p class="post-meta"><time datetime={published}>{date}</time></p>
                <p class="lede">
                    "Islands, the parts of a page that run in the browser as WebAssembly, can now "
                    "wait to load until they are needed, and call your server actions with typed "
                    "input. A form built this way still works with JavaScript turned off."
                </p>

                <h2 id="lazy-hydration">"Lazy hydration: islands load when they are needed"</h2>
                <p>
                    "An island used to start as soon as the page loaded. Now it can wait: "
                    <code>"load = \"visible\""</code> " starts it when it scrolls near the screen, "
                    <code>"\"idle\""</code> " once the browser has nothing else to do, and "
                    <code>"\"interaction\""</code> " on the first hover, focus or touch. "
                    <code>"\"now\""</code> " stays the default."
                </p>
                <figure class="figure">
                    <div class="figure-visual">
                        <div class="timeline">
                            {HYDRATION.iter().map(|(mode, cue, at)| view! {
                                <div class="timeline-row">
                                    <code class="timeline-mode">{*mode}</code>
                                    <div class="timeline-track" style={format!("--at: {at}%")}>
                                        <span class="timeline-cue">{*cue}</span>
                                    </div>
                                </div>
                            }).collect::<Vec<_>>()}
                            <div class="timeline-key">
                                <span class="key-static">"server HTML"</span>
                                <span class="key-live">"hydrated"</span>
                            </div>
                        </div>
                    </div>
                    <figcaption>"Each island stays the HTML the server sent until its moment comes. Then the WebAssembly takes it over, without rendering it again."</figcaption>
                </figure>
                <Code file="islands/src/lib.rs" code={LOAD} />
                <ul>
                    <li>"The WebAssembly is fetched once, when the first island on the page is due. A page whose islands all wait downloads none of it until then."</li>
                    <li>"A click that lands before an " <code>"\"interaction\""</code> " island has started is held and replayed afterwards, so the first press counts once."</li>
                    <li>"An unknown value is a compile error, not a silent default."</li>
                </ul>

                <h2 id="server-actions">"Typed server actions from WebAssembly islands"</h2>
                <p>
                    "Actions are the server functions your forms post to. An island can now call "
                    "one directly and show the answer in place, without a page load. The islands "
                    "crate cannot see server code, so it holds a small stub that names the action "
                    "and the form type it reads:"
                </p>
                <Code file="islands/src/lib.rs" code={STUB} />
                <p>"The action points back at the stub, and the compiler checks that the two agree:"</p>
                <Code file="app/rooms/[id]/page.rs" code={ACTION} />
                <p>
                    "If the stub names another action, or sends something other than the "
                    <code>"T"</code> " of the action's " <code>"Form<T>"</code>
                    ", the app does not build. In the island, call it from an event handler:"
                </p>
                <Code file="islands/src/lib.rs" code={CALL} />
                <figure class="figure">
                    <div class="figure-visual">
                        <div class="paths">
                            <div class="paths-pair">
                                <div class="paths-col">
                                    <span class="paths-label">"Island, started"</span>
                                    <div class="flow-step accent">"REQUEST_BOOKING.call(&form)"</div>
                                </div>
                                <div class="paths-col">
                                    <span class="paths-label">"JavaScript off"</span>
                                    <div class="flow-step"><span class="tok-tag">"<ActionForm>"</span>" post"</div>
                                </div>
                            </div>
                            <span class="fork join"></span>
                            <span class="flow-line"></span>
                            <div class="flow-step">"POST /_cf/action/3de323734bba96e4"</div>
                            <span class="flow-line"></span>
                            <div class="checks">
                                <span>"CSRF"</span>
                                <span>"2 MiB, 30 s"</span>
                                <span>"Form<BookingForm>"</span>
                                <span>"rate limit"</span>
                            </div>
                            <span class="flow-line"></span>
                            <div class="flow-step accent"><span class="tok-attr">"#[action]"</span>" request_booking"</div>
                            <span class="flow-line"></span>
                            <span class="fork split"></span>
                            <div class="paths-pair">
                                <div class="paths-col">
                                    <div class="flow-step">"200 or 422, JSON"</div>
                                    <span class="paths-label">"shown in place"</span>
                                </div>
                                <div class="paths-col">
                                    <div class="flow-step">"303 See Other"</div>
                                    <span class="paths-label">"or the page with errors"</span>
                                </div>
                            </div>
                        </div>
                    </div>
                    <figcaption>"One action, two ways in. The island's call and the plain form post go to the same URL through the same checks; only the answer differs."</figcaption>
                </figure>
                <ul>
                    <li>"The call is the same form post " <code>"<ActionForm>"</code> " makes, to the same URL, through the same checks: CSRF, size and time limits, " <code>"Form<T>"</code> " and the rate limit. Only the answer differs."</li>
                    <li>"Field errors come back as " <code>"CallError::Invalid"</code> ", one message per field. A success comes back as " <code>"Done"</code> ", with the flash messages the action left."</li>
                    <li>"The CSRF token comes from " <code>"GET /_cf/csrf"</code> ", once per page, so pages stay free of per-visitor tokens. Other sites cannot read it."</li>
                </ul>

                <h2 id="progressive-enhancement">"Progressive enhancement: still a plain form without JavaScript"</h2>
                <p>
                    "Put the island inside an " <code>"<ActionForm>"</code> " and the page works "
                    "both ways. Before the WebAssembly starts, or with JavaScript off, the form "
                    "posts as usual and the page comes back with the errors and what was typed. "
                    "Once the island has started, it answers instead: errors appear next to the "
                    "fields, the input stays, and the URL does not change."
                </p>
                <figure class="figure">
                    <div class="figure-visual shots">
                        <img src="/blog/booking-invalid.png" width="340" height="332" loading="lazy"
                            alt="The booking form after the island called the action with no name and 0 nights: \"Tell us your name\" and \"Choose from 1 to 14 nights\" show under the fields, which keep what was typed." />
                        <img src="/blog/booking-done.png" width="340" height="332" loading="lazy"
                            alt="The same form after a valid request for Ada, 3 nights: the notice \"Thanks Ada, we got your request.\" shows under the button, without a page load." />
                    </div>
                    <figcaption>"The booking island in the hello example, answering in place: the field errors for an empty name and 0 nights, then the action's flash message after a valid request. Real server answers, styled to match this site."</figcaption>
                </figure>
                <p>
                    "The hello example shows this at " <code>"/rooms/{id}/book"</code>
                    ", next to the plain form at " <code>"/rooms/{id}"</code>
                    ". A browser test in CI checks both paths: one click before the island starts "
                    "sends exactly one request, and with JavaScript off the form posts and redirects."
                </p>

                <h2 id="bundle-size">"Bundle size: what it costs"</h2>
                <p>
                    "The hello example's islands, now with the action client and a booking form, "
                    "download as 58.8 KB gzipped: 53.0 KB of WebAssembly and a 5.9 KB script. A "
                    "release-only test fails the build over 60 KB. That is little headroom, so a "
                    "smaller bundle comes before more island features. Pages without islands still "
                    "send no JavaScript at all."
                </p>

                <figure class="figure">
                    <div class="figure-visual">
                        <div class="bars">
                            <div class="bars-head">
                                <span></span>
                                <span><b>"60 KB budget"</b></span>
                            </div>
                            <div class="bar-row">
                                <span class="bar-name">"0.0.3"<small>"58.8 KB"</small></span>
                                <div class="bar-track">
                                    <span class="bar-seg bar-wasm" style="--w: 82.8%">"53.0 KB"</span>
                                    <span class="bar-seg bar-js" style="--w: 9.2%" title="5.9 KB"></span>
                                </div>
                            </div>
                            <div class="bars-key">
                                <span class="key-wasm">"WebAssembly"</span>
                                <span class="key-js">"script, 5.9 KB"</span>
                            </div>
                        </div>
                    </div>
                    <figcaption>"The hello example's islands against the budget, gzipped. About 1.2 KB of room is left."</figcaption>
                </figure>

                <h2 id="upgrade">"Upgrade to 0.0.3"</h2>
                <Code lang={Lang::Shell} file="Terminal" code={UPGRADE} />
                <p>"Coldforge is pre-alpha: expect breaking changes before 0.1."</p>
                <h2 id="read-more">"Read more"</h2>
                <ul>
                    <li><a href={Route::DocsIslands}>"Islands in the docs"</a></li>
                    <li><a href={Route::DocsActions}>"Actions and forms in the docs"</a></li>
                    <li><a href={format!("{GITHUB}/pull/30")}>"Lazy hydration (#30)"</a></li>
                    <li><a href={format!("{GITHUB}/pull/31")}>"Actions from islands (#31)"</a></li>
                    <li><a href={format!("{GITHUB}/tree/main/examples/hello")}>"The hello example"</a></li>
                    <li><a href={Route::Roadmap}>"What comes next, on the roadmap"</a></li>
                </ul>
            </article>
        </main>
    }
}
