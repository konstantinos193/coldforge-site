//! The Coldforge website, built with Coldforge: a home page, the docs, the roadmap and the blog.
//!
//! Run it with `cargo run -p site` and open <http://127.0.0.1:3000>.

pub mod blog;
pub mod highlight;
pub mod seo;

/// The repository, for links out of the site.
pub const GITHUB: &str = "https://github.com/konstantinos193/coldforge";

/// Shown wherever the site names Next.js: we compare with it, we are not part of it.
pub const TRADEMARK: &str = "Next.js is a trademark of Vercel, Inc. Coldforge is not affiliated \
    with or endorsed by Vercel.";

coldforge::app!();
