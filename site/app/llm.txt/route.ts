import { index } from '@/lib/manual';

export const dynamic = 'force-static';

export async function GET() {
  return new Response(await index(), { headers: { 'Content-Type': 'text/plain; charset=utf-8' } });
}
