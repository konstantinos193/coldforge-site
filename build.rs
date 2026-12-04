//! Generates the routes from `app/`, and the day each page last changed in git (for the
//! sitemap and structured data). Without git, or for an uncommitted page, the date is left out.

use std::path::Path;
use std::process::Command;

fn main() {
    coldforge::build();

    let mut pages = Vec::new();
    find_pages(Path::new("app"), "app", &mut pages);
    pages.sort();

    let mut out = String::from(
        "/// The day each `page.rs` last changed in git, as of the build.\n\
         pub const LAST_MODIFIED: &[(&str, &str)] = &[\n",
    );
    for file in pages {
        if let Some(date) = last_commit_day(&file) {
            out.push_str(&format!("    ({file:?}, {date:?}),\n"));
        }
    }
    out.push_str("];\n");

    let Some(dir) = std::env::var_os("OUT_DIR") else {
        panic!("cargo sets OUT_DIR for build scripts");
    };
    if let Err(error) = std::fs::write(Path::new(&dir).join("last_modified.rs"), out) {
        panic!("cannot write last_modified.rs: {error}");
    }
}

/// Collects `page.rs` files as forward-slash paths, the same on every OS.
fn find_pages(dir: &Path, prefix: &str, found: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if path.is_dir() {
            find_pages(&path, &format!("{prefix}/{name}"), found);
        } else if name == "page.rs" {
            found.push(format!("{prefix}/page.rs"));
        }
    }
}

fn last_commit_day(file: &str) -> Option<String> {
    let output = Command::new("git")
        .args(["log", "-1", "--format=%cs", "--", file])
        .output()
        .ok()?;
    let day = String::from_utf8(output.stdout).ok()?.trim().to_owned();
    (output.status.success() && day.len() == 10).then_some(day)
}
