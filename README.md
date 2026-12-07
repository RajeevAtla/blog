# blog

Rajeev Atla's [blog](https://rajeevatla.com/blog/) is built from Markdown by a
small Rust program. Typst compiles the equations to MathML at build time.

## Build and preview

Install [rustup](https://rustup.rs/), [Typst 0.15.0](https://github.com/typst/typst/releases/tag/v0.15.0)
on your PATH, and Python 3 for the local server and output checks.
Set the TYPST environment variable to use a specific compiler executable.

    cargo run --locked -- --base-path "" --url http://localhost:8000
    python -m http.server 8000 --directory dist

Open <http://localhost:8000> and rerun the Cargo command after editing a post.
For a production build under the configured /blog path:

    cargo run --locked --release -- --production
    python script/check_site.py

## Write a post

Add a dated Markdown file in _posts with title, categories, and optionally
comments in its YAML front matter. Use $x^2$ for inline Typst math and a
double-dollar block for display math. Use site-root-relative paths such as
/assets/images/diagram3.png for local images so the generator can add the
deployment base path. Site settings live in site.toml.

## Checks and deployment

GitHub Actions checks Rust formatting, Clippy, tests, Markdown style, spelling,
and the generated site. Successful master builds publish dist to GitHub Pages.
