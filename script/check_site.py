import argparse
from html.parser import HTMLParser
from pathlib import Path
import subprocess
from urllib.parse import unquote, urlsplit
import xml.etree.ElementTree as ET


class Page(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.links = []
        self.math = 0
        self.literal_math = False
        self.in_code = 0
        self.feed(path.read_text(encoding="utf-8"))

    def handle_starttag(self, tag, attrs):
        attributes = dict(attrs)
        for name in ("href", "src"):
            if attributes.get(name):
                self.links.append(attributes[name])
        self.math += tag == "math"
        if tag in ("code", "pre"):
            self.in_code += 1

    def handle_endtag(self, tag):
        if tag in ("code", "pre"):
            self.in_code -= 1

    def handle_data(self, data):
        if not self.in_code and "$$" in data:
            self.literal_math = True


def verify(base):
    errors = []
    tracked = subprocess.check_output(["git", "ls-files", "-z"]).decode().split("\0")
    for filename in tracked:
        if filename.endswith((".yml", ".yaml")) and not filename.startswith(".github/workflows/"):
            errors.append(f"Unexpected YAML file: {filename}")

    output = Path("dist")
    files = sorted(output.rglob("*.html"))
    posts = list(Path("_posts").glob("*.md"))
    expected_pages = len(posts) + 2  # Homepage and 404.
    if len(files) != expected_pages:
        errors.append(f"Expected {expected_pages} HTML pages, got {len(files)}")

    equations = 0
    for path in files:
        page = Page(path)
        if path.name not in ("index.html", "404.html"):
            equations += page.math
        if page.literal_math:
            errors.append(f"{path}: unrendered display math")
        for link in page.links:
            parsed = urlsplit(link)
            if parsed.scheme or parsed.netloc or not parsed.path:
                continue
            if parsed.path == base or parsed.path.startswith(f"{base}/"):
                target = output / unquote(parsed.path[len(base):].lstrip("/"))
            elif parsed.path.startswith("/"):
                errors.append(f"{path}: link outside {base!r}: {link}")
                continue
            else:
                target = path.parent / unquote(parsed.path)
            if target.is_dir():
                target /= "index.html"
            if not target.is_file():
                errors.append(f"{path}: broken link {link}")

    if not equations:
        errors.append("No Typst MathML in the generated posts")
    for name in ("feed.xml", "sitemap.xml"):
        try:
            ET.parse(output / name)
        except (OSError, ET.ParseError) as error:
            errors.append(f"{name}: {error}")
    if errors:
        raise SystemExit("\n".join(errors))
    print(f"Checked {len(files)} pages, {equations} post equations, local links, feed and sitemap")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Verify the generated blog")
    parser.add_argument("--base-path", default="/blog")
    verify(parser.parse_args().base_path)
