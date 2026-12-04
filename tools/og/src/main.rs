//! Renders the social cards and icons into `public/`:
//!
//! - `og/<page>.png`, a 1200x630 card for every page in `site::seo::PAGES`
//! - `favicon.ico` (48x48) and `apple-touch-icon.png` (180x180), from `logo.svg`
//!
//! Run it after adding or renaming a page, and commit the images:
//!
//! ```sh
//! cargo run -p og
//! ```
//!
//! Cards are drawn from SVG with the site's own fonts (in `fonts/`, SIL Open Font License) and
//! its mark, so they match the pages. Nothing here runs in production.

use std::error::Error;
use std::path::{Path, PathBuf};

use resvg::{tiny_skia, usvg};
use site::Route;
use site::seo::{PAGES, Page};

const WIDTH: u32 = 1200;
const HEIGHT: u32 = 630;

const TEXT: &str = "#ededed";
const MUTED: &str = "#a1a1a1";
const DIM: &str = "#6b6b6b";

fn main() -> Result<(), Box<dyn Error>> {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR"));
    let public = tool.join("../../public");

    let mut options = usvg::Options::default();
    for font in [
        "Inter-Regular.ttf",
        "Inter-SemiBold.ttf",
        "JetBrainsMono-Regular.ttf",
    ] {
        options
            .fontdb_mut()
            .load_font_file(tool.join("fonts").join(font))?;
    }
    let mark = std::fs::read_to_string(public.join("mark.svg"))?;
    let logo = std::fs::read_to_string(public.join("logo.svg"))?;

    let cards = public.join("og");
    std::fs::create_dir_all(&cards)?;
    let mut written = Vec::new();
    for page in &PAGES {
        let svg = if page.route == Route::Home {
            home_card(page, &mark)
        } else {
            doc_card(page, &mark, &logo)
        };
        let path = cards.join(format!("{}.png", page.card()));
        std::fs::write(&path, render(&svg, &options, WIDTH, HEIGHT)?)?;
        println!("wrote {}", path.display());
        written.push(path);
    }
    remove_stale(&cards, &written)?;

    let favicon = render(&logo, &options, 48, 48)?;
    std::fs::write(public.join("favicon.ico"), ico(&favicon, 48)?)?;
    let touch = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="180" height="180" viewBox="0 0 180 180"><rect width="180" height="180" fill="#000"/>{}</svg>"##,
        nest(&logo, 26.0, 26.0, 128.0, 128.0)
    );
    std::fs::write(
        public.join("apple-touch-icon.png"),
        render(&touch, &options, 180, 180)?,
    )?;
    println!("wrote favicon.ico and apple-touch-icon.png");
    Ok(())
}

/// A docs page: brand top left, the heading large, its docs group under it in mono, the page's
/// address at the bottom, and the outline mark from the home page bleeding off the right edge.
fn doc_card(page: &Page, mark: &str, logo: &str) -> String {
    let size = fit(page.heading, 104.0, 720.0);
    let tracking = -0.045 * size;
    let address = format!("coldforge.app{}", page.route.href());
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" viewBox="0 0 {WIDTH} {HEIGHT}">
  <rect width="{WIDTH}" height="{HEIGHT}" fill="#000"/>
  {mark}
  {logo}
  <text x="146" y="117" font-family="Inter" font-weight="600" font-size="34" letter-spacing="-0.7" fill="{TEXT}">Coldforge</text>
  <text x="76" y="372" font-family="Inter" font-weight="600" font-size="{size}" letter-spacing="{tracking}" fill="{TEXT}">{heading}</text>
  <text x="80" y="446" font-family="JetBrains Mono" font-size="30" fill="{MUTED}">{section}</text>
  <text x="80" y="562" font-family="JetBrains Mono" font-size="22" fill="{DIM}">{address}</text>
</svg>"##,
        mark = nest(mark, 812.0, 52.0, 560.0, 532.0),
        logo = nest(logo, 80.0, 78.0, 52.0, 52.0),
        heading = escape(page.heading),
        section = escape(page.section),
        address = escape(&address),
    )
}

/// The home page: the mark, the name across it, and the one-line pitch, centred like the hero.
fn home_card(page: &Page, mark: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" viewBox="0 0 {WIDTH} {HEIGHT}">
  <rect width="{WIDTH}" height="{HEIGHT}" fill="#000"/>
  {mark}
  <text x="600" y="420" text-anchor="middle" font-family="Inter" font-weight="600" font-size="124" letter-spacing="-6.2" fill="{TEXT}">Coldforge</text>
  <text x="600" y="492" text-anchor="middle" font-family="JetBrains Mono" font-size="30" fill="{MUTED}">{section}</text>
</svg>"##,
        mark = nest(mark, 330.0, 18.0, 540.0, 513.0),
        section = escape(page.section),
    )
}

/// Places a standalone SVG document inside another at the given box.
fn nest(svg: &str, x: f32, y: f32, width: f32, height: f32) -> String {
    let start = svg.find("<svg").unwrap_or(0);
    svg[start..].replacen(
        "<svg ",
        &format!(r#"<svg x="{x}" y="{y}" width="{width}" height="{height}" "#),
        1,
    )
}

/// The largest font size up to `max` at which `text` stays about `width` pixels wide.
fn fit(text: &str, max: f32, width: f32) -> f32 {
    // Inter SemiBold with tight tracking measures about 0.48 em per character.
    let estimate = 0.48 * text.chars().count() as f32;
    (width / estimate).min(max).floor()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn render(
    svg: &str,
    options: &usvg::Options,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, Box<dyn Error>> {
    let tree = usvg::Tree::from_str(svg, options)?;
    let mut pixmap = tiny_skia::Pixmap::new(width, height).ok_or("zero-sized image")?;
    let size = tree.size();
    let scale = tiny_skia::Transform::from_scale(
        width as f32 / size.width(),
        height as f32 / size.height(),
    );
    resvg::render(&tree, scale, &mut pixmap.as_mut());
    Ok(pixmap.encode_png()?)
}

/// Wraps one PNG in an ICO container, which every browser and Google's favicon fetcher read.
fn ico(png: &[u8], size: u8) -> Result<Vec<u8>, Box<dyn Error>> {
    let length = u32::try_from(png.len())?;
    let mut out = Vec::with_capacity(22 + png.len());
    out.extend_from_slice(&[0, 0, 1, 0, 1, 0]); // reserved, type 1 (icon), one image
    out.extend_from_slice(&[size, size, 0, 0]); // width, height, no palette, reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // colour planes
    out.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
    out.extend_from_slice(&length.to_le_bytes());
    out.extend_from_slice(&22u32.to_le_bytes()); // the image starts after this header
    out.extend_from_slice(png);
    Ok(out)
}

/// Deletes cards for pages that no longer exist.
fn remove_stale(dir: &Path, keep: &[PathBuf]) -> Result<(), Box<dyn Error>> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "png") && !keep.contains(&path) {
            std::fs::remove_file(&path)?;
            println!("removed {}", path.display());
        }
    }
    Ok(())
}
