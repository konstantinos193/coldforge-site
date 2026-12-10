use coldforge::prelude::*;

use crate::Route;
use crate::_components::ui::*;
use crate::highlight::Lang;

const TOC: &[(&str, &str)] = &[
    ("setup", "Set up"),
    ("island", "Write an island"),
    ("load", "When it starts"),
    ("actions", "Call an action"),
    ("without-javascript", "Without JavaScript"),
    ("limits", "Limits"),
];

const SETUP: &str = r#"# islands/Cargo.toml: a crate of its own, so server code cannot reach the browser
[dependencies]
coldforge = { version = "0.0.4", default-features = false, features = ["island"] }
serde = { version = "1", features = ["derive"] }

# Cargo.toml: the app uses the islands, and its build script compiles them to wasm
[dependencies]
coldforge = "0.0.4"
my-app-islands = { path = "islands" }

[build-dependencies]
coldforge = { version = "0.0.4", default-features = false, features = ["build-islands"] }"#;

const TARGET: &str = "rustup target add wasm32-unknown-unknown";

const COUNTER: &str = r#"use coldforge::prelude::*;

#[island]
pub fn Counter(start: i32) -> View {
    let count = signal(start);
    let doubled = memo(move || count.get() * 2);
    view! {
        <button on:click={move |_| count.update(|n| *n -= 1)}>"-"</button>
        <output>{count}</output>
        <button on:click={move |_| count.update(|n| *n += 1)}>"+"</button>
        <p>"Doubled: " {doubled}</p>
        <button disabled={move || count.get() == start} on:click={move |_| count.set(start)}>
            "Reset"
        </button>
    }
}"#;

const USE: &str = r#"use my_app_islands::{Counter, CounterProps};

#[page]
async fn page() -> View {
    view! { <Counter start={3} /> }
}"#;

const LOAD: &str = r#"#[island(load = "visible")]      // within 200 px of the viewport
pub fn Comments(post: u32) -> View { /* ... */ }

#[island(load = "idle")]         // once the page has loaded and the browser is idle
pub fn Clock() -> View { /* ... */ }

#[island(load = "interaction")]  // on the first hover, focus or touch
pub fn BookingFields(room: u32) -> View { /* ... */ }"#;

const STUB: &str = r#"use serde::{Deserialize, Serialize};

/// What the form sends. The island builds one; the action reads one.
#[derive(Serialize, Deserialize)]
pub struct BookingForm {
    pub room: u32,
    pub name: String,
    pub nights: String,
}

/// The server's `request_booking` action, as islands call it.
pub const REQUEST_BOOKING: ServerAction<BookingForm> = ServerAction::new("request_booking");"#;

const ACTION: &str = r#"#[action(client = my_app_islands::REQUEST_BOOKING)]
async fn request_booking(
    State(state): State<AppState>,
    session: Session,
    Form(form): Form<BookingForm>,
) -> Result<Redirect> {
    let request = state.check_booking(&form)?; // an Invalid with field errors
    session.flash("notice", format!("Thanks {}, we got your request.", request.name));
    state.save(request).await?;
    Ok(Redirect::back())
}"#;

const CALL: &str = r#"let send = move |event: Event| {
    event.prevent_default(); // the island answers, not a page load
    let form = BookingForm {
        room,
        name: form_value(&event, "name").unwrap_or_default(),
        nights: form_value(&event, "nights").unwrap_or_default(),
    };
    spawn(async move {
        match REQUEST_BOOKING.call(&form).await {
            Ok(done) => notice.set(done.flash("notice").map(str::to_owned)),
            Err(CallError::Invalid(errors)) => {
                name_error.set(errors.error("name").map(str::to_owned));
                nights_error.set(errors.error("nights").map(str::to_owned));
            }
            Err(error) => message.set(Some(error.to_string())),
        }
    });
};"#;

const FALLBACK: &str = r#"#[page]
async fn page(Path(id): Path<u32>, form: FormState<request_booking>) -> View {
    view! {
        <ActionForm action={request_booking}>
            <input type="hidden" name="room" value={id} />
            <BookingFields
                room={id}
                name={form.old("name").unwrap_or_default().to_owned()}
                name_error={form.error("name").map(str::to_owned)}
            />
        </ActionForm>
    }
}"#;

#[page]
fn page() -> View {
    view! {
        <DocPage section="Building your app" title="Islands" toc={TOC}
            prev={Some((Route::DocsComponents, "Components"))}
            next={Some((Route::DocsActions, "Actions and forms"))}>
            <p class="lede">
                "A page ships no JavaScript. The interactive parts are islands: "
                <a href={Route::DocsComponents}>"components"</a> " the server renders into the page like any other, which then run in the browser as "
                "WebAssembly. The rest of the page stays plain HTML."
            </p>

            <h2 id="setup">"Set up"</h2>
            <p>
                "Islands live in a crate of their own, " <code>"islands/"</code> ", which the app "
                "depends on. The app's build script compiles it to WebAssembly and embeds the wasm "
                "and a small script in the binary under content hashes. No other tool is needed, "
                "and Node never is."
            </p>
            <Code lang={Lang::Toml} file="Cargo.toml" code={SETUP} />
            <Code lang={Lang::Shell} file="Terminal" code={TARGET} />
            <p>
                "Set " <code>"COLDFORGE_SKIP_ISLANDS=1"</code> " to build without compiling them: "
                "pages still render the islands, they just do not start in the browser."
            </p>

            <h2 id="island">"Write an island"</h2>
            <p>
                "Mark a component " <code>"#[island]"</code> ". In the browser it does not render "
                "again: it finds the HTML the server sent and binds the buttons and the parts "
                "that change."
            </p>
            <Code file="islands/src/lib.rs" code={COUNTER} />
            <Code file="app/counter/page.rs" code={USE} />
            <ul>
                <li>
                    <code>"signal(value)"</code> " holds state, " <code>"memo(f)"</code>
                    " derives from it, and " <code>"effect(f)"</code> " runs code when they "
                    "change, in the browser only."
                </li>
                <li>
                    <code>"{count}"</code> ", " <code>"{doubled}"</code> " and "
                    <code>"{move || ...}"</code> " are text that follows the signals they read. "
                    "Attribute values written the same way follow them too."
                </li>
                <li>
                    <code>"on:click={...}"</code> " attaches a listener. Handlers are type-checked "
                    "in the server build as well."
                </li>
                <li>"Anything else renders once, on the server."</li>
            </ul>

            <h2 id="load">"When it starts"</h2>
            <p>
                "By default an island starts as soon as the page loads. It can wait instead. The "
                "wasm is fetched only when the first island on the page is due, so a page whose "
                "islands all wait downloads none of it until then."
            </p>
            <Code code={LOAD} />
            <p>
                "A click that lands on an " <code>"\"interaction\""</code> " island before it is "
                "ready is held and replayed once it is, so it is never lost and never counted twice."
            </p>

            <h2 id="actions">"Call an action"</h2>
            <p>
                "An island can call " <a href={Route::DocsActions}>"the same action a form posts to"</a>
                ". The islands crate cannot see the server's code, so it declares a stub: the "
                "action's name and the form it reads. The action points back at the stub, and the "
                "build fails if the name or the form type do not match."
            </p>
            <Code file="islands/src/lib.rs" code={STUB} />
            <Code file="app/rooms/[id]/page.rs" code={ACTION} />
            <p>"Call it from a handler with " <code>"spawn"</code> ":"</p>
            <Code file="islands/src/lib.rs" code={CALL} />
            <ul>
                <li>
                    "The call is the same form post " <code>"<ActionForm>"</code> " makes, to the "
                    "same URL, through the same checks: CSRF, size and time limits, "
                    <code>"Form<T>"</code> " and the rate limit. Only the answer differs."
                </li>
                <li>
                    "Field errors come back as " <code>"CallError::Invalid"</code> ". A redirect "
                    "comes back as " <code>"Done"</code> ", with the flash messages the action "
                    "left, taken out of the session so the next page does not show them again."
                </li>
                <li>
                    "The CSRF token comes from " <code>"GET /_cf/csrf"</code> ", once per page. "
                    "Pages stay free of per-visitor tokens, and other sites cannot read it."
                </li>
                <li>
                    <code>"form_value(&event, \"name\")"</code> " reads a field as it is now, "
                    "including what was typed before the island started."
                </li>
            </ul>

            <h2 id="without-javascript">"Without JavaScript"</h2>
            <p>
                "Put the island inside an " <code>"<ActionForm>"</code> " and the page works with "
                "JavaScript off, or before the island starts: the form posts as usual, and the "
                "page passes the old input and errors to the island as props."
            </p>
            <Code file="app/rooms/[id]/book/page.rs" code={FALLBACK} />
            <p>
                "The hello example in the repository does exactly this at "
                <code>"/rooms/{id}/book"</code> ", and is tested in Chromium with JavaScript on "
                "and off."
            </p>

            <h2 id="limits">"Limits"</h2>
            <ul>
                <li>
                    "Props travel to the browser as JSON, so they must be "
                    <code>"Serialize + Deserialize"</code> ". Islands take no children and no "
                    "generics, and their names must be unique in the crate."
                </li>
                <li>
                    "A " <code>"{move || ...}"</code> " must return text for now. Parts that "
                    "appear, disappear or repeat as a list are on the "
                    <a href={Route::Roadmap}>"roadmap"</a> "; until then, toggle "
                    <code>"hidden"</code> ". If your app is mostly such parts, "
                    <a href={Route::CompareLeptos}>"Leptos may fit better"</a> "."
                </li>
                <li>
                    "All islands share one download. The hello example, with four counters and "
                    "the booking form, is 59 KB gzipped, script included, in a release build."
                </li>
            </ul>
        </DocPage>
    }
}
