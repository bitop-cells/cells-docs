import { full } from '@/lib/manual';

export const dynamic = 'force-static';

export async function GET() {
  return new Response(await full(), { headers: { 'Content-Type': 'text/plain; charset=utf-8' } });
}
