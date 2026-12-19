use coldforge::prelude::*;

use crate::Route;
use crate::_components::ui::*;
use crate::highlight::Lang;

const TOC: &[(&str, &str)] = &[
    ("setup", "Set up"),
    ("island", "Write an island"),
    ("structure", "Conditions and lists"),
    ("load", "When it starts"),
    ("actions", "Call an action"),
    ("javascript", "Use JavaScript"),
    ("js-events", "Events from npm components"),
    ("without-javascript", "Without JavaScript"),
    ("limits", "Limits"),
];

const SETUP: &str = r#"# islands/Cargo.toml: a crate of its own, so server code cannot reach the browser
[dependencies]
coldforge = { version = "0.0.9", default-features = false, features = ["island"] }
serde = { version = "1", features = ["derive"] }

# Cargo.toml: the app uses the islands, and its build script compiles them to wasm
[dependencies]
coldforge = "0.0.9"
my-app-islands = { path = "islands" }

[build-dependencies]
coldforge = { version = "0.0.9", default-features = false, features = ["build-islands"] }"#;

const NEW: &str = "coldforge new my-app --islands";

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

const STRUCTURE: &str = r#"#[island]
pub fn Checklist(tasks: Vec<Task>) -> View {
    let tasks = signal(tasks);
    let shown = signal(true);
    let toggle = move |_| shown.update(|on| *on = !*on);
    view! {
        <button on:click={toggle}>"Hide or show"</button>
        {move || shown.get().then(|| view! {
            <ul>
                {each(move || tasks.get(), |task| task.id, move |task| view! {
                    <li><input type="checkbox" /> {task.text}</li>
                })}
            </ul>
        })}
    }
}"#;

/// From the doc comment of `each_item` in coldforge-island.
const EACH_ITEM: &str = r#"let todos = signal(vec![Todo { id: 1, text: "Milk".into() }]);
view! {
    <ul>{each_item(move || todos.get(), |todo| todo.id, |todo| view! {
        <li>
            <input type="checkbox" />
            {move || todo.with(|todo| todo.text.clone())}
        </li>
    })}</ul>
}"#;

/// From the doc comment of `on_js_event` in coldforge-island.
const JS_EVENT: &str = r#"#[derive(serde::Deserialize)]
struct Week { week: u32, percent: u32 }

#[island]
pub fn WeekPicked() -> View {
    let picked = signal(None::<Week>);
    on_js_event("occupancy-week", move |week: Week| picked.set(Some(week)));
    view! {
        <p>{move || picked.with(|w| w.as_ref().map(|w| format!("Week {}", w.week)))}</p>
    }
}"#;

const JAVASCRIPT: &str = r#"use wasm_bindgen::prelude::*;

#[wasm_bindgen(inline_js = "export function shout(s) { alert(s); }")]
extern "C" {
    fn shout(text: &str);
}

// islands/js/clipboard.js is an ES module; "/" is the islands crate's root.
#[wasm_bindgen(module = "/js/clipboard.js")]
extern "C" {
    fn copy(text: &str);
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

#[page(static)]
fn page() -> View {
    view! {
        <DocPage section="Building your app" title="Islands" toc={TOC}
            prev={Some((Route::DocsComponents, "Components"))}
            next={Some((Route::DocsNpm, "npm components"))}>
            <p class="lede">
                "A page ships no JavaScript of its own. The interactive parts are islands: "
                <a href={Route::DocsComponents}>"components"</a> " the server renders into the page like any other, which then run in the browser as "
                "WebAssembly. The rest of the page stays plain HTML."
            </p>

            <h2 id="setup">"Set up"</h2>
            <p>
                "Islands live in a crate of their own, " <code>"islands/"</code> ", which the app "
                "depends on. The app's build script compiles it to WebAssembly and embeds the wasm "
                "and a small script in the binary under content hashes. No other tool is needed, "
                "and no Node, unless you also use " <a href={Route::DocsNpm}>"npm components"</a> "."
            </p>
            <Code lang={Lang::Toml} file="Cargo.toml" code={SETUP} />
            <Code lang={Lang::Shell} file="Terminal" code={TARGET} />
            <p>
                "To start with all of this in place, run " <code>"coldforge new my-app --islands"</code>
                ". It writes the islands crate with a counter, shows the counter on the home page "
                "and sets up the build. It also works with " <code>"--db sqlite"</code> "."
            </p>
            <Code lang={Lang::Shell} file="Terminal" code={NEW} />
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
                    "Attribute values written the same way follow them too. A closure can also "
                    "return a view, which the next section covers."
                </li>
                <li>
                    <code>"on:click={...}"</code> " attaches a listener. Handlers are type-checked "
                    "in the server build as well."
                </li>
                <li>"Anything else renders once, on the server."</li>
            </ul>

            <h2 id="structure">"Conditions and lists"</h2>
            <p>
                "A " <code>"{move || ...}"</code> " may return text, a number, a view, or an "
                <code>"Option"</code> " or " <code>"Vec"</code> " of those. When it runs again, "
                "what it showed is removed, with the signals, effects and listeners it created, "
                "and the new view is created in its place. "
                <code>"{move || open.get().then(|| view! { <p>\"Details\"</p> })}"</code>
                " shows and hides a paragraph."
            </p>
            <p>
                <code>"each(items, key, view)"</code> " keeps a list in step with a signal. Rows "
                "are matched by key: a row that stays keeps its nodes and its state (a ticked box, "
                "typed text, focus) and is moved into place, a new key gets a new row, and a row "
                "whose key is gone is removed with its signals."
            </p>
            <p>
                <code>"each"</code> " builds a row once, from its item: an item edited in place "
                "under the same key does not change its row. When items change in place, use "
                <code>"each_item(items, key, view)"</code> ": the view gets the item as a signal "
                "that follows the list, so the row shows the new data and keeps its state."
            </p>
            <Code file="islands/src/lib.rs" code={EACH_ITEM} />
            <Code file="islands/src/lib.rs" code={STRUCTURE} />
            <ul>
                <li>"Only " <code>"items"</code> " is watched. Signals read while a row is built do not rebuild the list."</li>
                <li><code>"on_cleanup(f)"</code> " runs " <code>"f"</code> " when the effect that registered it runs again, or when the part or row that owns it goes. Use it for timers and listeners of your own."</li>
                <li>"The hello example shows a list that hides, shows and reorders at " <code>"/counter/list"</code> "."</li>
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

            <h2 id="javascript">"Use JavaScript"</h2>
            <p>
                "An island can call JavaScript through wasm-bindgen, inline or from a file in the "
                "islands crate."
            </p>
            <Code file="islands/src/lib.rs" code={JAVASCRIPT} />
            <p>
                "Each snippet and file is served as an ES module of its own under "
                <code>"/_cf/islands/snippets/"</code> ", with a content hash in its name and a "
                "long cache lifetime. Editing the file rebuilds the islands. There is no bundler, "
                "so a module cannot import another relative file such as " <code>"./x.js"</code>
                ": the build fails and says so. Absolute URLs and bare names are left alone. Each "
                "module adds a request the first time an island loads."
            </p>
            <p>
                "For a whole component someone already wrote, such as a chart, bundle it from "
                <a href={Route::DocsNpm}>"React or Preact packages on npm"</a> " instead."
            </p>

            <h3 id="js-events">"Events from npm components"</h3>
            <p>
                "An " <a href={Route::DocsNpm}>"npm component"</a> " on the same page can tell an "
                "island what happened. Its " <code>"emit(name, detail)"</code> " reaches "
                <code>"on_js_event"</code> ", which reads the detail into a Rust type. A detail "
                "that does not fit is reported in the console and skipped, and the listener goes "
                "with the island."
            </p>
            <Code file="islands/src/lib.rs" code={JS_EVENT} />

            <h2 id="without-javascript">"Without JavaScript"</h2>
            <p>
                "Put the island inside an " <code>"<ActionForm>"</code> " and the page works with "
                "JavaScript off, or before the island starts: the form posts as usual, and the "
                "page passes the old input and errors to the island as props."
            </p>
            <p>
                "Any " <code>"<ActionForm>"</code> " on a page that loads the islands script also "
                "gets sent with " <code>"fetch"</code> ", with no island code. The answer replaces "
                "the body and the title, the islands in it start, and the address changes only "
                "after a redirect. If the request fails, the answer is not HTML, or it is a "
                "403 or 413, the form posts natively instead. "
                <a href={format!("{}#fetch", Route::DocsActions)}>"Actions and forms"</a>
                " has the details."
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
                    "Islands are parts of a page, not a whole app: there is no client-side "
                    "navigation. If your app is mostly such parts, "
                    <a href={Route::CompareLeptos}>"Leptos may fit better"</a> "."
                </li>
                <li>
                    "All islands share one download. The hello example, with its counters, the "
                    "list, the booking form and the chart's week, is 58.0 KB gzipped, script "
                    "included, in a release build of 0.0.9. In release builds "
                    <code>"wasm-opt -Oz"</code>
                    " runs when it is installed, for about 3% more. " <code>"COLDFORGE_WASM_OPT"</code>
                    " names the binary and " <code>"off"</code> " skips it. A release-only test "
                    "fails the build over 60 KB."
                </li>
            </ul>
        </DocPage>
    }
}
