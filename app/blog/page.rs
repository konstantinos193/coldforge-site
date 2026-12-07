//! The blog's index: every post, newest first.

use coldforge::prelude::*;

use crate::blog::POSTS;

#[page]
fn page() -> View {
    view! {
        <main class="blog">
            <p class="crumbs">"Project"</p>
            <h1>"Blog"</h1>
            <p class="lede">"Releases and news from Coldforge."</p>
            <p class="updated">
                "Follow along with the " <a href="/blog/feed.xml">"RSS feed"</a> "."
            </p>
            <ol class="posts">
                {POSTS.iter().map(|post| {
                    let page = post.page();
                    view! {
                        <li>
                            <a class="post-card" href={post.route.clone()}>
                                <span class="post-tile" aria-hidden="true">
                                    <img src="/logo.svg" alt="" width="22" height="22" />
                                    <strong>{post.tile}</strong>
                                </span>
                                <div>
                                    <time datetime={post.published}>{post.date}</time>
                                    <h2>{page.heading}</h2>
                                    <p>{page.description}</p>
                                </div>
                            </a>
                        </li>
                    }
                }).collect::<Vec<_>>()}
            </ol>
        </main>
    }
}
