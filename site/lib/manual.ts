import { renderPlaceholder, type PlaceholderData } from 'fumadocs-core/mdx-plugins/remark-llms.runtime';
import { llms, type InferPageType } from 'fumadocs-core/source';
import { site } from './site';
import { source } from './source';
import { diagramToMarkdown } from './diagrams';

type Page = InferPageType<typeof source>;
type Item = ReturnType<typeof source.getPageTree>['children'][number];

export function markdownPath(page: Page) {
  return '/markdown/' + (page.slugs.join('/') || 'index') + '.md';
}

// Use the sidebar order so installation precedes the first launch in both exports.
function contents(items: Item[]): Array<Page | string> {
  return items.flatMap((item): Array<Page | string> => {
    if (item.type === 'separator') return [String(item.name)];
    if (item.type === 'folder') {
      return [String(item.name), ...contents(item.index ? [item.index, ...item.children] : item.children)];
    }
    const page = source.getNodePage(item);
    if (!page) throw Error('Missing public guide ' + item.url);
    return [page];
  });
}

export const guides = contents(source.getPageTree().children);

export function index() {
  const lines = [
    '# Bitop Cells',
    '',
    '> Self-hosted Linux microVMs for coding agents. Install a private controller, register a worker and give a runner bounded access.',
    '',
    'Each link opens a Markdown guide. Examples marked as lab features require separate builds or permissions.',
    '',
    '- [Full manual](' + site.docs + '/llms-full.txt)',
  ];
  for (const item of guides) {
    if (typeof item === 'string') lines.push('', '## ' + item, '');
    else lines.push('- [' + item.data.title + '](' + site.docs + markdownPath(item) + ') — ' + item.data.description);
  }
  return lines.join('\n') + '\n';
}

function image({ attributes: a }: PlaceholderData) {
  return '![' + a.alt + '](' + a.src + ')';
}

function titled({ attributes: a, children }: PlaceholderData) {
  const title = a.title || a.name || a.value;
  const label = a.href ? '[' + title + '](' + a.href + ')' : '**' + title + '**';
  return '\n\n' + (title ? label + '\n\n' : '') + children.trim() + '\n\n';
}

// A saved page should still link to the right section or screenshot. Preserve every
// character of command examples and their output, including relative paths.
function resolveLinks(body: string, url: string) {
  let fence = '';
  return body.split('\n').map(line => {
    if (fence) {
      if (line.trim().startsWith(fence) && line.trim().slice(fence.length).trim() === '') fence = '';
      return line;
    }
    fence = line.match(/^\s*(`{3,}|~{3,})/)?.[1] ?? '';
    if (fence) return line;
    return line.replace(/\]\(([#/][^)\s]*)\)/g, (_, path) => '](' + new URL(path, url).href + ')');
  }).join('\n');
}

export const manual = llms(source, {
  async renderPage(page) {
    const url = site.docs + page.url;
    const body = await renderPlaceholder(await page.data.getText('processed'), {
      img: image, ImageZoom: image, Card: titled, Accordion: titled, Tab: titled,
      Folder: titled, File: titled,
      DocsWalkthrough: ({ attributes: a }) => diagramToMarkdown(String(a.id || '')),
      Callout: block => titled({ ...block, attributes: {
        title: block.attributes.title || block.attributes.type || 'Note',
      } }),
    });
    return ['# ' + page.data.title, '> ' + page.data.description, '[Web guide](' + url + ')',
      resolveLinks(body, url).trim()].join('\n\n') + '\n';
  },
});

export async function full() {
  const pages = guides.filter((item): item is Page => typeof item !== 'string');
  return (await Promise.all(pages.map(page => manual.page(page)))).join('\n---\n\n');
}
