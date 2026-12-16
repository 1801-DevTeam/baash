# SPDX-License-Identifier: GPL-3.0-or-later
"""Run after build.py to check the static site without network access."""
import json
import re
from pathlib import Path
from urllib.parse import urljoin, urlsplit
from xml.etree import ElementTree

from bs4 import BeautifulSoup
from metadata import META, ORIGIN, REPO, route

root = Path(__file__).resolve().parent / "public"
urls = {ORIGIN + route(k) for k in META}
locations = [e.text for e in ElementTree.parse(root / "sitemap.xml").findall(".//{*}loc")]
assert len(locations) == len(urls) and set(locations) == urls
assert (root / "robots.txt").read_text().splitlines() == [
    "User-agent: *", "Allow: /", "Sitemap: " + ORIGIN + "/sitemap.xml"]
assert {ORIGIN + "/" + p.relative_to(root).as_posix()[:-10] for p in root.rglob("index.html")} == urls

assert "@i:" not in (root / "assets/search.js").read_text(encoding="utf-8")
ids, links, titles, summaries = {}, [], set(), set()
for url in locations:
    path = root / urlsplit(url).path[1:] / "index.html"
    doc = BeautifulSoup(path.read_text(encoding="utf-8"), "html.parser")
    key = doc.body["data-route"]
    assert route(key) == urlsplit(url).path
    assert len(doc.select("h1")) == 1 and not doc.select("select,article[hidden]"), url
    assert len(doc.select('link[rel=canonical]')) == 1
    assert doc.select_one('link[rel=canonical]')["href"] == url
    assert doc.select_one('meta[property="og:url"]')["content"] == url
    assert doc.title.text == META[key][0] and doc.title.text not in titles, url
    titles.add(doc.title.text)
    summary = doc.select_one('meta[name=description]')["content"]
    assert summary == META[key][1] and summary not in summaries, url
    summaries.add(summary)
    graph = json.loads(doc.select_one('script[type="application/ld+json"]').string)["@graph"]
    assert graph[0]["url"] == url
    if key != "home":
        assert graph[-1]["itemListElement"][-1]["item"] == url
        assert doc.select_one('#side a[aria-current=page]')["href"] == route(key)
    else:
        assert doc.select_one('meta[name=google-site-verification]')
        assert doc.select_one('meta[name="msvalidate.01"]')
    ids[url] = {node["id"] for node in doc.select("[id]")}
    assert len(ids[url]) == len(doc.select("[id]")), url
    for attr in ("href", "src", "poster", "data-src"):
        links.extend((url, tag[attr]) for tag in doc.select(f"[{attr}]"))
    for selector in ('meta[property="og:image"]','meta[name="twitter:image"]'):
        links.append((url, doc.select_one(selector)["content"]))

# Keep the release usable when GitHub's API is unavailable.
tag = (root.parent / "preview.txt").read_text().strip()
prefix = f"{REPO}/releases/download/"
expected = {"baash-windows-x64.zip", "baash-macos-arm64.tar.gz", "baash-macos-x86_64.tar.gz",
            "baash-linux-x86_64.tar.gz", "baash-source.tar.gz", "baash-windows-msys2-sources.zip",
            "SHA256SUMS"}
assert {href for url, href in links if url == ORIGIN + route("install") and href.startswith(prefix)} == {
    f"{prefix}{tag}/{name}" for name in expected}

repo = root.parent.parent
for file in [repo / "README.md", repo / "CONTRIBUTING.md", *repo.glob("docs/*.md"), *repo.glob("release/*.md")]:
    for href in re.findall(re.escape(ORIGIN) + r"/[\w./#-]*", file.read_text(encoding="utf-8")):
        assert not href.startswith(ORIGIN + "/#"), (file, href)
        links.append((ORIGIN + "/", href))
for url, href in links:
    target, _, anchor = urljoin(url, href).partition("#")
    if target.startswith(ORIGIN + "/"):
        if target in urls:
            assert not anchor or anchor in ids[target], (url, href)
        else:
            assert (root / urlsplit(target).path[1:]).is_file(), (url, href)
print(f"Verified {len(urls)} pages and {len(links)} link and asset references.")
