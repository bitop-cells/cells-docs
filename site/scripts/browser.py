"""Exercise the Fumadocs export and bundled search index without a server."""

import mimetypes
import os
import re
from pathlib import Path
from urllib.parse import urlsplit

from playwright.sync_api import expect, sync_playwright

site = "https://docs.cells.bitop.dev"
root = Path(__file__).resolve().parents[1]
out = root / "out"
errors = []
policy = re.search(
    r'Content-Security-Policy "([^"]+)"',
    (root / "nginx/security-headers.conf").read_text(),
)[1]


def serve(route):
    url = urlsplit(route.request.url)
    file = (out / (url.path.strip("/") or "index.html")).resolve()
    if not file.is_file():
        file = Path(str(file) + ".html")
    if (
        url.netloc != "docs.cells.bitop.dev"
        or out not in file.parents
        or not file.is_file()
    ):
        errors.append(route.request.url)
        route.abort()
        return
    route.fulfill(
        body=file.read_bytes(),
        content_type=mimetypes.guess_type(file.name)[0] or "application/json",
        headers={"Content-Security-Policy": policy},
    )


pages = re.findall(r"<loc>([^<]+)</loc>", (out / "sitemap.xml").read_text())
for route in (
    "first-cell", "agents/apps", "agents/compute", "agents/sdk", "operators/deployment",
    "operators/installation", "operators/hosts", "operators/management", "quickstart",
):
    assert site + "/docs/" + route in pages, route
with sync_playwright() as pw:
    browser = pw.chromium.launch(channel=os.getenv("BROWSER_CHANNEL", "chrome"))
    page = browser.new_page()
    page.set_default_timeout(8000)
    page.set_default_navigation_timeout(20000)
    page.route("**/*", serve)
    page.on("pageerror", lambda error: errors.append(str(error)))
    for width in [320, 768, 1440]:
        page.set_viewport_size({"width": width, "height": 920})
        page.emulate_media(color_scheme="dark" if width == 768 else "light")
        for url in pages:
            page.goto(url)
            page.evaluate("document.fonts.ready")
            if url.rstrip("/") == site:
                expect(page.locator("h1")).to_contain_text("coding agents")
                expect(page.locator(".start a").first).to_have_attribute(
                    "href", "/docs/operators/installation")
                expect(page.locator(".start a").last).to_have_attribute(
                    "href", "/docs/first-cell")
                expect(page.locator(".session-example a")).to_have_attribute(
                    "href", "https://cells.bitop.dev/#workflow")
                expect(page.locator(".session-example code")).to_have_text(
                    ["create_cell", "start_process", "check_port"])
                for item in page.locator(".hub a").all():
                    item.focus()
                    expect(item).to_be_focused()
            if os.getenv("CAPTURES") and url.rstrip("/") in (
                site, site + "/docs", site + "/docs/operators/installation", site + "/docs/operators/hosts"
            ):
                label = {site: "landing", site + "/docs": "guide"}.get(
                    url.rstrip("/"), url.rstrip("/").split("/")[-1])
                page.evaluate("window.scrollTo(0, 0)")
                page.screenshot(path=Path(os.environ["CAPTURES"]) / f"{label}-{width}.png")
            assert page.evaluate(
                "document.documentElement.scrollWidth <= window.innerWidth"
            ), (width, url)
        print(f"PASS {len(pages)} pages at {width}px")
    page.goto(site)
    for label, path in [
        ("Install Bitop Cells", "operators/installation"),
        ("Register a worker", "operators/hosts"),
        ("Launch your first Cell", "first-cell"),
        ("Run an app", "agents/apps"),
        ("Connect private services", "networking"),
        ("Find your machines", "my-work"),
        ("Deploy and upgrade", "operators/deployment"),
        ("Manage the fleet", "operators/management"),
    ]:
        expect(page.locator(".tracks a").filter(has_text=label)).to_have_attribute(
            "href", "/docs/" + path
        )
    page.goto(site + "/docs/first-cell", wait_until="networkidle")
    page.keyboard.press("ControlOrMeta+k")
    dialog = page.get_by_role("dialog")
    for term in ("Install Bitop Cells", "Register a worker", "Manage the fleet",
                 "Launch your first Cell", "Work in a Cell", "Python and TypeScript SDKs", "cleanup"):
        dialog.locator("input").first.fill(term)
        expect(dialog).to_contain_text(re.compile(term, re.I))
    page.keyboard.press("Escape")
    expect(dialog).not_to_be_visible()
    browser.close()
assert not errors, errors[:5]
print("PASS offline keyboard search and dismissal")
