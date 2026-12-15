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

// Every published guide is usable without running the UI. Text exports must
// preserve examples verbatim and must never include component source or private files.
const guideIndex = read('out/llms.txt');
const manual = read('out/llms-full.txt');
assert.equal(read('out/llm.txt'), guideIndex);
assert.equal(read('out/llm-full.txt'), manual);
assert(guideIndex.startsWith('# Bitop Cells\n\n> '));
assert(guideIndex.includes(site.origin + '/llms-full.txt'));
const expected = new Set([...pages.keys()].filter(p => p !== '/')
  .map(p => '/markdown/' + (p === '/docs' ? 'index' : p.slice('/docs/'.length)) + '.md'));
const files = [...guideIndex.matchAll(/^- \[[^\]]+\]\((https?:\/\/[^)]+\.md)\)/gm)].map(([, href]) => {
  const url = new URL(href);
  assert.equal(url.origin, site.origin);
  return url.pathname;
});
assert.equal(files.length, expected.size, 'Duplicate or missing guide in llms.txt');
assert.deepEqual(new Set(files), expected, 'The text index must cover exactly the public guides');
const code = /^([ \t]*)(`{3,}|~{3,})[^\n]*\n[\s\S]*?^\1\2[ \t]*$/gm;
const book = files.map(file => {
  const markdown = read('out' + file);
  const src = read('content/docs/' + file.slice('/markdown/'.length) + 'x');
  const route = file === '/markdown/index.md' ? '/docs' : '/docs/' + file.slice('/markdown/'.length, -3);
  assert(markdown.startsWith('# ') && markdown.includes('[Web guide](' + site.origin + route + ')'), file);
  assert.deepEqual(markdown.match(code), src.match(code), 'Changed code example in ' + file);
  const prose = markdown.replace(code, '');
  assert(!/[\0\uFFFD]|<\/?[A-Za-z]|(?:localhost|127\.0\.0\.1)\/Users\/|\[object Object\]/.test(prose.replace(/`[^`\n]*`/g, '')), 'Unrendered markup in ' + file);
  for (const [, href] of prose.matchAll(/\]\(([^)\s]+)\)/g)) {
    assert(href.startsWith('https://'), 'Relative link ' + href + ' in ' + file);
    checkLink(route, href);
  }
  return markdown;
});
assert.equal(manual, book.join('\n---\n\n'), 'Full manual differs from individual pages');
console.log('PASS Markdown indexes, full manual and', files.length, 'individual guides with original code');
