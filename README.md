# coldforge.app

The website and documentation for [Coldforge](https://github.com/konstantinos193/coldforge),
live at **https://coldforge.app**.

It is an ordinary Coldforge app: it depends on the published `coldforge` crate, the same way
your own app would, and builds into one binary with every page, style and file from `public/`
inside it.

## Run it

```sh
cargo run
```

Then open http://localhost:3000. Pages live in `app/`, shared code in `src/`, static files in
`public/`.

```sh
cargo test            # renders every page and checks the links
cargo clippy --all-targets
```

## Search and link previews

Every page has a row in `src/seo.rs`: its `<title>`, description and docs group. From that one
table the site serves the canonical URL, Open Graph and X card tags, JSON-LD (the site, the
software, the page and its breadcrumbs), `/sitemap.xml` with each page's last git commit date,
and `/llms.txt`.

Each page also has a 1200x630 card in `public/og/`, drawn in Rust from the site's own mark and
fonts:

```sh
cargo run -p og   # after adding or renaming a page; commit the images
```

`tests/seo.rs` crawls the site from `/` and fails when a linked page is missing from the table
or has no card.

## Deploy

`deploy/deploy.sh` builds a static musl binary on your machine, uploads it, and swaps it in
behind Traefik with a blue/green switch: the new container has to answer before traffic moves
to it, and the previous release stays stopped for an instant rollback.

```sh
cp deploy/.env.example deploy/.env   # set DEPLOY_HOST and DEPLOY_SSH_KEY
deploy/deploy.sh                     # ship origin/main
deploy/deploy.sh <commit>            # ship a specific commit
deploy/deploy.sh status              # what is live
deploy/deploy.sh rollback            # back to the previous release
```

Builds come from a separate checkout at the exact commit (`../cf-site-build`), so uncommitted
work never ships. Needs `rustup`, `ssh` and `scp`; works from Linux, macOS and Git Bash on
Windows.

## Contributing

Fixes to the docs are welcome. Changes to the framework itself go to
[konstantinos193/coldforge](https://github.com/konstantinos193/coldforge).

## License

Dual licensed under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option.
