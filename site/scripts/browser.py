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
        content_type=("text/markdown" if file.suffix == ".md" else
                      mimetypes.guess_type(file.name)[0] or "application/json"),
        headers={"Content-Security-Policy": policy},
    )


pages = re.findall(r"<loc>([^<]+)</loc>", (out / "sitemap.xml").read_text())
for route in (
    "first-cell", "agents/apps", "agents/compute", "agents/sdk", "agents/project-app",
    "reference/cli", "reference/api",
    "operators/deployment",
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
            if url.endswith("/docs/my-work"):
                page.wait_for_load_state("networkidle")
                triggers = page.locator('article [role="button"][aria-haspopup="dialog"]:has(img)')
                expect(triggers).to_have_count(4)
                first = triggers.first
                first.focus()
                page.keyboard.press("Enter")
                viewer = page.get_by_role("dialog", name="Image Viewer")
                expect(viewer).to_be_visible()
                expect(viewer.locator("figure img").first).to_be_in_viewport()
                page.keyboard.press("ArrowRight")
                expect(viewer.locator("figure img").nth(1)).to_be_in_viewport(ratio=0.95)
                page.keyboard.press("Escape")
                expect(viewer).not_to_be_visible()
                expect(triggers.nth(1)).to_be_focused()
                triggers.last.locator('img').click()
                expect(viewer.locator("figure img").last).to_be_in_viewport()
                viewer.get_by_role("button", name="Close").click()
                expect(viewer).not_to_be_visible()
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
    page.goto(site + "/docs/agents/sdk", wait_until="networkidle")
    python = page.get_by_role("tab", name="Python", exact=True).first
    typescript = page.get_by_role("tab", name="TypeScript", exact=True).first
    python.focus()
    page.keyboard.press("ArrowRight")
    expect(typescript).to_be_focused()
    page.keyboard.press("Enter")
    expect(typescript).to_have_attribute("aria-selected", "true")
    expect(page.get_by_role("tabpanel").filter(has_text="@bitop/cells").first).to_be_visible()
    page.goto(site + "/docs/reference/agent-docs", wait_until="networkidle")
    for filename in ("llm.txt", "llms.txt", "llm-full.txt", "llms-full.txt"):
        expect(page.get_by_role("link", name=filename, exact=True)).to_have_attribute(
            "href", "/" + filename)
    page.get_by_role("link", name="llms.txt", exact=True).click()
    expect(page).to_have_url(site + "/llms.txt")
    expect(page.locator("body")).to_contain_text("/markdown/agents/compute.md")
    page.goto(site + "/docs/first-cell", wait_until="networkidle")
    expect(page.locator("article .fd-steps > .fd-step")).to_have_count(5)
    expect(page.get_by_role("link", name="View Markdown", exact=True)).to_have_attribute(
        "href", "/markdown/first-cell.md")
    # Exercise the browser copy path without reading or changing the user's clipboard.
    page.evaluate("""() => {
        Object.defineProperty(navigator, "clipboard", {value: {
            async write(items) { window.copied = await (await items[0].getType('text/plain')).text(); }
        }});
    }""")
    page.get_by_role("button", name="Copy Markdown").click()
    expect(page.get_by_role("button", name="Copied Markdown")).to_be_visible()
    assert page.evaluate("window.copied") == (out / "markdown/first-cell.md").read_text()
    page.keyboard.press("ControlOrMeta+k")
    dialog = page.get_by_role("dialog")
    for term in ("Install Bitop Cells", "Register a worker", "Manage the fleet",
                 "Launch your first Cell", "Work in a Cell", "Python and TypeScript SDKs",
                 "Deploy a three-Cell application", "Back up and restore the ledger",
                 "Troubleshoot an installation", "Configuration by role", "cleanup"):
        dialog.locator("input").first.fill(term)
        expect(dialog).to_contain_text(re.compile(term, re.I))
    page.keyboard.press("Escape")
    expect(dialog).not_to_be_visible()
    browser.close()
assert not errors, errors[:5]
print("PASS keyboard search, steps, language tabs, screenshot zoom, gallery navigation and Markdown exports")
