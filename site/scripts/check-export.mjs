import { strict as assert } from 'node:assert';
import { readFileSync, readdirSync, statSync } from 'node:fs';

const read = path => readFileSync(path, 'utf8');
const exists = path => statSync(path, { throwIfNoEntry: false })?.isFile();
const pages = new Map([['/', read('out/index.html')]]);
const site = new URL(pages.get('/').match(/<link rel="canonical" href="([^"]+)"/)[1]);
const sitemap = read('out/sitemap.xml');
const index = JSON.parse(read('out/api/search'));
const results = Object.values(index.docs.docs);
const linked = new Set(['/']);

for (const file of readdirSync('content/docs', { recursive: true })) {
  if (!file.endsWith('.mdx')) continue;
  const route = '/docs/' + file.slice(0, -4);
  const path = route.replace(/\/index$/, '');
  pages.set(path, read('out' + path + '.html'));
  assert(results.some(entry => entry.type === 'page' && entry.url === path), 'Missing search entry ' + path);
  for (const [, block] of read('content/docs/' + file).matchAll(/^```json\n([\s\S]*?)^```/gm)) {
    JSON.parse(block);
  }
}

function checkLink(from, href) {
  const url = new URL(href, new URL(from, site));
  assert.equal(url.protocol, 'https:', 'Insecure URL on ' + from);
  if (url.origin !== site.origin) return;
  const path = decodeURIComponent(url.pathname);
  const target = pages.get(path);
  assert(target || exists('out' + path), 'Broken link on ' + from + ' to ' + path);
  if (target && url.hash) {
    const id = decodeURIComponent(url.hash.slice(1));
    assert(target.includes('id="' + id + '"'), 'Missing heading on ' + path + ' #' + id);
  }
  if (from !== path && target) linked.add(path);
}

for (const [path, html] of pages) {
  assert(!html.includes('platform.cells.bitop.dev'), 'Installation-specific sign-in on ' + path);
  const canonical = new URL(path, site).href;
  assert.equal(new URL(html.match(/<link rel="canonical" href="([^"]+)"/)[1]).href, canonical, 'Missing canonical URL ' + path);
  assert(sitemap.includes('<loc>' + canonical + '</loc>'), 'Missing from sitemap ' + path);
  for (const [, href] of html.matchAll(/\s(?:href|src)="([^"]+)"/g)) checkLink(path, href);
  assert(html.includes('<h1'), 'Missing heading on ' + path);
}
assert.deepEqual(linked, new Set(pages.keys()), 'Unlinked page');
for (const entry of results) checkLink('/', entry.url);
console.log('PASS', pages.size, 'pages, local links, headings, assets, JSON examples, sitemap and', results.length, 'search entries');
