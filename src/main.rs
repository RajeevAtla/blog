use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result, bail, ensure};
use chrono::NaiveDate;
use pulldown_cmark::{CodeBlockKind, CowStr, Event, Options, Parser, Tag, TagEnd, html};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Site {
    title: String,
    description: String,
    url: String,
    base_path: String,
    show_excerpts: bool,
    disqus_shortname: String,
    author: Author,
    social: Social,
}

#[derive(Deserialize)]
struct Author {
    name: String,
    email: String,
}

#[derive(Deserialize)]
struct Social {
    github: String,
    linkedin: String,
}

#[derive(Deserialize)]
struct Metadata {
    title: String,
    categories: String,
    #[serde(default)]
    comments: bool,
}

struct Post {
    source: PathBuf,
    meta: Metadata,
    date: NaiveDate,
    route: String,
    markdown: String,
    html: String,
    excerpt: String,
}

impl Post {
    fn read(source: PathBuf) -> Result<Self> {
        let input = fs::read_to_string(&source)?.replace("\r\n", "\n");
        let (front, markdown) = input
            .strip_prefix("---\n")
            .and_then(|input| input.split_once("\n---\n"))
            .context("missing YAML front matter")?;
        let meta: Metadata = serde_yaml_ng::from_str(front)?;
        let filename = source
            .file_stem()
            .and_then(|value| value.to_str())
            .context("invalid filename")?;
        let mut parts = filename.splitn(4, '-');
        let date = parts.by_ref().take(3).collect::<Vec<_>>().join("-");
        let date = NaiveDate::parse_from_str(&date, "%Y-%m-%d")?;
        let slug = parts.next().context("missing post slug")?;
        ensure!(is_route_segment(slug), "invalid post slug: {slug}");
        let mut route = String::new();
        for category in meta.categories.split_whitespace() {
            ensure!(
                is_route_segment(category),
                "invalid post category: {category}"
            );
            route.push('/');
            route.push_str(&category.to_ascii_lowercase());
        }
        route.push_str(&format!("/{}/{slug}.html", date.format("%Y/%m/%d")));
        Ok(Self {
            source,
            meta,
            date,
            route,
            markdown: markdown.trim_start().into(),
            html: String::new(),
            excerpt: String::new(),
        })
    }
}

fn is_route_segment(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
}

fn main() -> Result<()> {
    let mut site: Site = toml::from_str(&fs::read_to_string("site.toml")?)?;
    let mut production = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--production" => production = true,
            "--base-path" => {
                site.base_path = args.next().context("--base-path requires a value")?
            }
            "--url" => site.url = args.next().context("--url requires a value")?,
            _ => bail!("unknown argument {arg}; use --production, --base-path, or --url"),
        }
    }
    ensure!(
        site.base_path.is_empty()
            || (site.base_path.starts_with('/')
                && !site.base_path.ends_with('/')
                && site
                    .base_path
                    .split('/')
                    .skip(1)
                    .all(|part| !part.is_empty()
                        && part != "."
                        && part != ".."
                        && part
                            .bytes()
                            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte)))),
        "base path must be empty or a slash-prefixed path without a trailing slash"
    );
    let mut posts = Vec::new();
    for entry in fs::read_dir("_posts")? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            posts.push(Post::read(path.clone()).with_context(|| path.display().to_string())?);
        }
    }
    posts.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.route.cmp(&b.route)));
    let mut routes = std::collections::BTreeSet::new();
    for post in &posts {
        ensure!(
            routes.insert(&post.route),
            "duplicate post URL {}",
            post.route
        );
    }

    let temp = tempfile::tempdir_in(".")?;
    let (mut equations, math_css) = compile_math(&posts, temp.path())?;
    for (index, post) in posts.iter_mut().enumerate() {
        let (body, excerpt) =
            render_markdown(&post.markdown, &site.base_path, &mut equations, index)?;
        post.html = body;
        post.excerpt = excerpt;
    }
    ensure!(equations.is_empty(), "unused Typst equations");

    let output = Path::new("dist");
    // Stage the complete build so a bad edit leaves the previous preview available.
    let staging = temp.path().join("site");
    copy_assets(Path::new("assets"), &staging.join("assets"))?;
    write(&staging, "assets/css/math.css", &math_css)?;
    emit_site(&site, &posts, &staging, production)?;
    if output.exists() {
        fs::rename(output, temp.path().join("previous")).context("moving the previous dist/")?;
    }
    if let Err(error) = fs::rename(&staging, output) {
        let previous = temp.path().join("previous");
        if previous.exists() {
            fs::rename(previous, output).context("restoring the previous dist/")?;
        }
        return Err(error).context("publishing dist/");
    }
    println!(
        "Built {} posts in dist/ (base path {:?})",
        posts.len(),
        site.base_path
    );
    Ok(())
}

type Equations = BTreeMap<(usize, usize), String>;

fn markdown_options() -> Options {
    Options::ENABLE_MATH
        | Options::ENABLE_SMART_PUNCTUATION
        | Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
}

fn compile_math(posts: &[Post], temp: &Path) -> Result<(Equations, String)> {
    let mut input = String::new();
    let mut locations = Vec::new();
    for (index, post) in posts.iter().enumerate() {
        for (event, offset) in
            Parser::new_ext(&post.markdown, markdown_options()).into_offset_iter()
        {
            let (formula, display) = match event {
                Event::InlineMath(text) => (text, false),
                Event::DisplayMath(text) => (text, true),
                _ => continue,
            };
            let source_line = post.markdown[..offset.start].lines().count() + 1;
            // Math events exclude the Markdown delimiters. Each wrapper makes the
            // corresponding MathML fragment independently identifiable.
            ensure!(
                !formula.contains('$'),
                "{} (body line {source_line}): unexpected dollar sign in equation",
                post.source.display()
            );
            let padding = if display { " " } else { "" };
            let id = locations.len();
            locations.push((index, offset.start, source_line, input.lines().count() + 1));
            input.push_str(&format!(
                "#html.elem(\"div\", attrs: (id: \"equation-{id}\"), ${padding}{}{padding}$)\n",
                formula.trim()
            ));
        }
    }
    if locations.is_empty() {
        return Ok((BTreeMap::new(), String::new()));
    }
    let source = temp.join("equations.typ");
    let output = temp.join("equations.html");
    fs::write(&source, input)?;
    let compiler = std::env::var_os("TYPST").unwrap_or_else(|| "typst".into());
    let result = Command::new(compiler)
        .args([
            "compile",
            "--features",
            "html",
            "--diagnostic-format",
            "short",
        ])
        .arg(&source)
        .arg(&output)
        .output()
        .context("run Typst 0.15.0 (install typst or set TYPST)")?;
    let diagnostics = String::from_utf8_lossy(&result.stderr);
    if !result.status.success() {
        for diagnostic in diagnostics.lines() {
            if let Some(line) = diagnostic
                .split("equations.typ:")
                .nth(1)
                .and_then(|rest| rest.split(':').next())
                .and_then(|line| line.parse::<usize>().ok())
                && let Some((post, _, body_line, _)) =
                    locations.iter().rev().find(|location| location.3 <= line)
            {
                eprintln!(
                    "{} (body line {body_line}): {diagnostic}",
                    posts[*post].source.display()
                );
            }
        }
        bail!("Typst compilation failed:\n{diagnostics}");
    }

    let document = fs::read_to_string(output)?;
    let mut equations = BTreeMap::new();
    let mut remaining = document.as_str();
    for (id, (post, offset, body_line, _)) in locations.into_iter().enumerate() {
        let marker = format!("<div id=\"equation-{id}\">");
        let (_, after) = remaining
            .split_once(&marker)
            .context("Typst equation wrapper missing")?;
        let (fragment, rest) = after
            .split_once("</div>")
            .context("Typst equation wrapper incomplete")?;
        ensure!(
            fragment.starts_with("<math") && fragment.ends_with("</math>"),
            "{} (body line {body_line}): Typst did not emit MathML",
            posts[post].source.display()
        );
        equations.insert((post, offset), fragment.to_owned());
        remaining = rest;
    }
    let css = document
        .split("<style>")
        .skip(1)
        .filter_map(|style| style.split_once("</style>"))
        .map(|(css, _)| css)
        .collect::<Vec<_>>()
        .join("\n");
    Ok((equations, css))
}

fn internal_url<'a>(url: CowStr<'a>, base: &str) -> CowStr<'a> {
    if url.starts_with('/') && !url.starts_with("//") && !base.is_empty() {
        format!("{base}{url}").into()
    } else {
        url
    }
}

fn render_markdown(
    markdown: &str,
    base: &str,
    equations: &mut Equations,
    post: usize,
) -> Result<(String, String)> {
    let mut events = Vec::new();
    let mut excerpt_end = None;
    let mut asymptote = false;
    for (event, offset) in Parser::new_ext(markdown, markdown_options()).into_offset_iter() {
        if let Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(language))) = &event
            && language
                .split_whitespace()
                .next()
                .is_some_and(|name| name.eq_ignore_ascii_case("asymptote"))
        {
            asymptote = true;
            events.push(Event::Html(
                concat!(
                    "<details class=\"asymptote-code\"><summary>",
                    "<span class=\"code-expand\">Expand code</span>",
                    "<span class=\"code-collapse\">Collapse code</span>",
                    "</summary>\n"
                )
                .into(),
            ));
        }
        let ends_asymptote = asymptote && matches!(event, Event::End(TagEnd::CodeBlock));
        let event = match event {
            Event::InlineMath(_) | Event::DisplayMath(_) => {
                let display = matches!(event, Event::DisplayMath(_));
                let math = equations
                    .remove(&(post, offset.start))
                    .context("missing compiled equation")?;
                if display {
                    Event::InlineHtml(format!("<span class=\"display-math\">{math}</span>").into())
                } else {
                    Event::InlineHtml(math.into())
                }
            }
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => Event::Start(Tag::Link {
                link_type,
                dest_url: internal_url(dest_url, base),
                title,
                id,
            }),
            Event::Start(Tag::Image {
                link_type,
                dest_url,
                title,
                id,
            }) => Event::Start(Tag::Image {
                link_type,
                dest_url: internal_url(dest_url, base),
                title,
                id,
            }),
            event => event,
        };
        let ends_paragraph = matches!(event, Event::End(TagEnd::Paragraph));
        events.push(event);
        if ends_asymptote {
            events.push(Event::Html("</details>\n".into()));
            asymptote = false;
        }
        if ends_paragraph && excerpt_end.is_none() {
            excerpt_end = Some(events.len());
        }
    }
    let mut excerpt = String::new();
    if let Some(end) = excerpt_end {
        html::push_html(&mut excerpt, events[..end].iter().cloned());
    }
    let mut body = String::new();
    html::push_html(&mut body, events.into_iter());
    Ok((body, excerpt))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn write(root: &Path, path: &str, contents: &str) -> Result<()> {
    let path = root.join(path.trim_start_matches('/'));
    fs::create_dir_all(path.parent().context("output has no parent directory")?)?;
    fs::write(&path, contents).with_context(|| path.display().to_string())
}

fn copy_assets(source: &Path, output: &Path) -> Result<()> {
    fs::create_dir_all(output)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let path = entry.path();
        let output = output.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_assets(&path, &output)?;
        } else if entry.file_type()?.is_file() {
            fs::copy(path, output)?;
        }
    }
    Ok(())
}

fn page(site: &Site, title: &str, route: &str, content: &str, indexable: bool) -> String {
    let title = if title == site.title {
        escape(title)
    } else {
        format!("{} | {}", escape(title), escape(&site.title))
    };
    let base = escape(&site.base_path);
    let canonical = format!("{}{base}{}", escape(&site.url), escape(route));
    let author = escape(&site.author.name);
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="light dark">
<meta name="description" content="{description}">
{}
<title>{title}</title>
<link rel="canonical" href="{canonical}">
<link rel="alternate" type="application/atom+xml" href="{base}/feed.xml" title="RSS">
<link rel="icon" href="{base}/assets/images/favicons/favicon.ico">
<link rel="apple-touch-icon" href="{base}/assets/images/favicons/apple-touch-icon.png">
<script src="{base}/assets/js/theme.js"></script>
<link rel="stylesheet" href="{base}/assets/css/style.css">
<link rel="stylesheet" href="{base}/assets/css/math.css">
<link rel="stylesheet" href="{base}/assets/css/theme.css">
</head>
<body>
<header class="site-header">
  <div class="wrapper theme-header">
    <a class="site-title" rel="author" href="{base}/"> {site_title}</a>
    <button id="theme" class="theme-control" type="button" aria-label="Dark mode" aria-pressed="false" hidden>
      <svg class="theme-moon" viewBox="0 0 24 24" aria-hidden="true">
        <path d="M20.9 13.3A9 9 0 0 1 10.7 3.1 9 9 0 1 0 20.9 13.3Z"/>
      </svg>
      <svg class="theme-sun" viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="12" cy="12" r="4"/>
        <path d="M12 2v2m0 16v2M2 12h2m16 0h2M4.9 4.9l1.4 1.4m11.4 11.4 1.4 1.4m0-14.2-1.4 1.4M6.3 17.7l-1.4 1.4"/>
      </svg>
    </button>
  </div>
</header>
<main class="page-content" aria-label="Content">
  <div class="wrapper">{content}</div>
</main>
<footer class="site-footer h-card">
  <data class="u-url" href="{base}/"></data>

  <div class="wrapper">

    <div class="footer-col-wrapper">
      <div class="footer-col">
        <p class="feed-subscribe">
          <a href="{base}/feed.xml">
            <svg class="svg-icon orange">
              <use xlink:href="{base}/assets/minima-social-icons.svg#rss"></use>
            </svg><span>Subscribe</span>
          </a>
        </p>
        <ul class="contact-list">
          <li class="p-name">{author}</li>
          <li><a class="u-email" href="mailto:{email}">{email}</a></li>
        </ul>
      </div>
      <div class="footer-col">
        <p>{description}</p>
      </div>
    </div>

    <div class="social-links"><ul class="social-media-list"><li><a rel="me" href="https://github.com/{github}" title="{github}"><svg class="svg-icon grey"><use xlink:href="{base}/assets/minima-social-icons.svg#github"></use></svg></a></li><li><a rel="me" href="https://www.linkedin.com/in/{linkedin}" title="{linkedin}"><svg class="svg-icon grey"><use xlink:href="{base}/assets/minima-social-icons.svg#linkedin"></use></svg></a></li></ul>
</div>

  </div>

</footer>
</body>
</html>
"#,
        if indexable {
            ""
        } else {
            "<meta name=\"robots\" content=\"noindex\">"
        },
        site_title = escape(&site.title),
        email = escape(&site.author.email),
        github = escape(&site.social.github),
        linkedin = escape(&site.social.linkedin),
        description = escape(&site.description),
    )
}

fn emit_site(site: &Site, posts: &[Post], output: &Path, production: bool) -> Result<()> {
    let base = &site.base_path;
    let root_url = format!("{}{base}", site.url);
    let mut home = String::from("<div class=\"home\"><ul class=\"post-list\">");
    let mut sitemap = format!("<url><loc>{}/</loc></url>", escape(&root_url));
    let mut entries = String::new();
    for post in posts {
        let title = escape(&post.meta.title);
        let route = escape(&post.route);
        let iso_date = post.date.format("%Y-%m-%d");
        let date = post.date.format("%b %-d, %Y");
        let time = format!("<time datetime=\"{iso_date}\">{date}</time>");
        let excerpt = if site.show_excerpts {
            &post.excerpt
        } else {
            ""
        };
        home.push_str(&format!(
            "<li><span class=\"post-meta\">{date}</span><h3><a class=\"post-link\" href=\"{base}{route}\">{title}</a></h3>{excerpt}</li>\n"
        ));
        let comments = if production && post.meta.comments && !site.disqus_shortname.is_empty() {
            format!(
                "<div id=\"disqus_thread\"></div><script defer src=\"https://{}.disqus.com/embed.js\"></script><noscript>Enable JavaScript to view the comments.</noscript>",
                escape(&site.disqus_shortname)
            )
        } else {
            String::new()
        };
        let content = format!(
            "<article class=\"post h-entry\"><header class=\"post-header\"><h1 class=\"post-title p-name\">{title}</h1><p class=\"post-meta\">{time}</p></header><div class=\"post-content e-content\">{}</div>{comments}</article>",
            post.html
        );
        write(
            output,
            &post.route,
            &page(site, &post.meta.title, &post.route, &content, true),
        )?;
        let url = escape(&format!("{root_url}{}", post.route));
        sitemap.push_str(&format!(
            "<url><loc>{url}</loc><lastmod>{iso_date}</lastmod></url>\n"
        ));
        entries.push_str(&format!(
            "<entry><title>{title}</title><link href=\"{url}\"/><id>{url}</id><updated>{iso_date}T00:00:00Z</updated><content type=\"html\">{}</content></entry>\n",
            escape(&post.html.replace(&format!("\"{base}/"), &format!("\"{root_url}/")))
        ));
    }
    home.push_str("</ul></div>");
    write(
        output,
        "index.html",
        &page(site, &site.title, "/", &home, true),
    )?;
    let missing = "<div class=\"missing-page\"><h1>404! 404! 404! 404!</h1><p><strong> The page you requested was not found (ಥ﹏ಥ) </strong></p><p>The requested page could not be found. Try using one of the links above. </p></div>";
    write(
        output,
        "404.html",
        &page(site, "Page not found", "/404.html", missing, false),
    )?;
    let updated = posts
        .first()
        .map_or_else(|| "1970-01-01".to_owned(), |post| post.date.to_string());
    let root = escape(&root_url);
    write(
        output,
        "feed.xml",
        &format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\"><title>{}</title><subtitle>{}</subtitle><id>{root}/</id><link href=\"{root}/\"/><link href=\"{root}/feed.xml\" rel=\"self\"/><updated>{updated}T00:00:00Z</updated><author><name>{}</name></author>{entries}</feed>",
            escape(&site.title),
            escape(&site.description),
            escape(&site.author.name)
        ),
    )?;
    write(
        output,
        "sitemap.xml",
        &format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">{sitemap}</urlset>"
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jekyll_dates_categories_and_slug_case() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("2020-4-2-More-Plasma-Physics.md");
        fs::write(
            &path,
            "---\r\ntitle: Plasma\r\ncategories: PlasmaPhysics\r\n---\r\n\r\nPost\r\n",
        )?;
        let post = Post::read(path)?;
        assert_eq!(
            post.route,
            "/plasmaphysics/2020/04/02/More-Plasma-Physics.html"
        );
        assert_eq!(post.markdown, "Post\n");
        Ok(())
    }

    #[test]
    fn markdown_links_and_math_respect_their_context() -> Result<()> {
        let markdown =
            "[diagram](/assets/a.png) and $x$ and [$y$](https://example.com)\n\n$$z$$\n\n";
        let offsets: Vec<_> = markdown
            .match_indices('$')
            .map(|(offset, _)| offset)
            .collect();
        let mut math = BTreeMap::from([
            ((0, offsets[0]), "<math><mi>x</mi></math>".into()),
            ((0, offsets[2]), "<math><mi>y</mi></math>".into()),
            (
                (0, offsets[4]),
                "<math display=\"block\"><mi>z</mi></math>".into(),
            ),
        ]);
        let (body, excerpt) = render_markdown(markdown, "/blog", &mut math, 0)?;
        assert!(body.contains("href=\"/blog/assets/a.png\""));
        assert!(body.contains("href=\"https://example.com\""));
        assert!(body.contains("class=\"display-math\""));
        assert!(excerpt.contains("<math><mi>x</mi></math>"));
        assert!(!excerpt.contains("class=\"display-math\""));
        assert!(math.is_empty());
        Ok(())
    }
}
