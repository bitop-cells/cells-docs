import { manual, markdownPath } from '@/lib/manual';
import { source } from '@/lib/source';

export const dynamic = 'force-static';

export function generateStaticParams() {
  return source.getPages().map(page => ({ slug: markdownPath(page).split('/').slice(2) }));
}

export async function GET(_request: Request, { params }: RouteContext<'/markdown/[...slug]'>) {
  const path = '/markdown/' + (await params).slug.join('/');
  const page = source.getPages().find(page => markdownPath(page) === path);
  if (!page) return new Response(null, { status: 404 });
  return new Response(await manual.page(page), { headers: { 'Content-Type': 'text/markdown; charset=utf-8' } });
}
