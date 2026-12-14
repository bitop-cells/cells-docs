"""Exercise the laptop tracker in a temporary directory without GitHub or a server."""
import sys
import tempfile
from pathlib import Path
from unittest.mock import patch

from playwright.sync_api import sync_playwright

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "progress"))
import track

def exercise(browser, out, mock):
    local = dict(branch="main", sha="a"*40, dirty=2, ahead=0, behind=0,
                 subject="First </script><script>throw Error(1)</script>", committed_at=track.stamp())
    mock.return_value = local
    run = dict(name="Tests", status="completed", conclusion="success",
               url="https://github.com/bitop-cells/cells-docs/actions", updated_at=track.stamp(), sha=local["sha"])
    repo = dict(**local, checked=track.stamp(), runs=[run], prs=1, issues=2, release="rc")
    remote = dict.fromkeys(track.REPOS, repo)
    remote["cells-core"] = dict(repo, runs=[dict(run, sha="b"*40)])
    evil = 'Build <img src=x onerror="throw Error(2)">'
    remote["cells-cli"] = dict(repo, runs=[
        dict(run, conclusion="failure", failure=dict(job="verify", step="Check private sibling access", private_access=True)),
        dict(run, name="Lint", conclusion="failure", failure=dict(job="lint", step=evil, private_access=False)),
        dict(run, name="Docs", conclusion="failure", failure=None),
        dict(run, name="Old", sha="b"*40, conclusion="failure", failure=dict(job="x", step="Stale step", private_access=True))])
    remote["cells-docs"] = dict(repo, error="Unable to refresh")
    remote["cells-web"] = dict(repo, checked="2020-01-01T00:00:00Z")
    track.write_page(out, remote, True)
    errors = []
    page = browser.new_page()
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("request", lambda req: errors.append("unexpected network") if not req.url.startswith("file:") else None)
    page.goto((out/"index.html").as_uri())
    assert page.locator(".repo").count() == 9
    assert page.locator(".repo .pass").count() == 5
    assert page.locator(".repo .why").all_inner_texts() == [
        "Private dependency access · tests skipped", "Failed at " + evil]
    assert page.locator(".repo img").count() == 0
    for width in (1440, 1024, 768, 390, 320):
        page.set_viewport_size({"width":width,"height":860})
        for tab in ("roadmap","github","overview"):
            page.locator(f'nav [href="#{tab}"]').click()
            assert page.evaluate('document.documentElement.scrollWidth <= innerWidth'), (width,tab)
    page.locator("#showWork").click()
    assert page.locator("dialog").is_visible()
    page.keyboard.press("Escape")
    page.locator('[data-filter="Failing"]').click()
    assert page.locator(".repo").count() == 1
    page.locator(".repo").click()
    assert "Tests" in page.locator(".detail").inner_text()
    assert page.locator(".detail .why").all_inner_texts() == [
        "Private dependency access · tests skipped", "Failed at " + evil]
    assert page.locator(".detail img").count() == 0
    page.fill("#search","nothing")
    assert page.locator(".empty").is_visible()
    page.fill("#search","cli")
    page.locator('[data-filter="All"]').click()
    assert page.locator(".repo").count()==1
    local["dirty"]=3
    with patch.object(track,"stamp",return_value="2030-01-01T00:00:00Z"):
        track.write_page(out, remote, True)
    page.get_by_text("3 changed",exact=True).wait_for(timeout=16000)
    assert page.locator(".detail").is_visible() and page.input_value("#search")=="cli"
    assert not errors, errors
    print("PASS private file updates, navigation, CI states, filters, details, escaping and 5 widths")

if __name__=="__main__":
    with tempfile.TemporaryDirectory() as folder, sync_playwright() as pw:
        browser=pw.chromium.launch()
        with patch.object(track.sources, "local") as mock:
            exercise(browser, Path(folder), mock)
        browser.close()
