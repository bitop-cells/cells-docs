# Bitop Cells documentation site

This directory builds the public guides in Fumadocs and Next.js. The home page, articles, sitemap, search index and fonts ship together as static files. No private API, credentials or sibling checkouts are required.

## Develop

Use Node.js 22. From this directory, run `./check` for a clean dependency install, type check, production export and checks for local links, anchors, JSON examples and search entries. Run `npm run dev` to edit locally or `npm start` to serve a completed export.

With Chrome and Python Playwright 1.60.0 installed, run `python3 -B scripts/browser.py` after export. The test serves files from disk in an isolated browser, checks every page at three viewport widths and exercises keyboard search.

Edit the navigation in `content/docs/meta.json`, the articles in `content/docs` and the product, GitHub and documentation URLs in `lib/site.ts`. The home page is `app/page.tsx`. Update the local copies of logos, icons, `app/brand.css` and example screenshots from the Cells assets project when branding changes. Check light and dark themes, a 320px viewport, keyboard search and long code samples.

## Package

Run `docker build -t cells-docs:local .` here. The final image serves `out/` on port 8080 as UID 101. Provide a writable `/tmp` when the root filesystem is read-only. Use `/healthz` for health checks. Alternative static hosts must resolve extensionless paths to HTML and serve `/api/search` as the generated JSON file.

Host the guides independently of the website and personal portal. Public articles direct readers to their own portal. Publishing this site requires no access to either service.
