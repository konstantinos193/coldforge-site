//! Shown inside the layout, with status 404, for any URL that matches no page.

use coldforge::prelude::*;

use crate::Route;

pub fn metadata() -> Metadata {
    Metadata::new()
        .title("Page not found · Coldforge")
        .description("There is no page at this address on coldforge.app.")
        .meta("robots", "noindex, follow")
}

#[page]
fn page() -> View {
    view! {
        <main class="not-found">
            <p class="crumbs">"404"</p>
            <h1>"Page not found"</h1>
            <p class="lede">
                "Nothing lives at this address. It may have moved, or the link has a typo."
            </p>
            <div class="hero-actions">
                <a class="button light" href={Route::Home}>"Go home"</a>
                <a class="button dark" href={Route::Docs}>"Read the docs"</a>
            </div>
        </main>
    }
}
