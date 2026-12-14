import Link from 'next/link';
import { ArrowRight, Blocks, Bot, Check, Cpu, Network, PanelsTopLeft, Play, Server, Terminal } from 'lucide-react';
import { HomeLayout } from 'fumadocs-ui/layouts/home';
import { baseOptions } from '@/lib/layout.shared';
import { site } from '@/lib/site';

export const metadata = { alternates: { canonical: '/' } };

const tracks = [
  { title: 'Launch your first Cell', icon: Cpu, path: '/docs/first-cell',
    summary: 'Ask your agent to launch Ubuntu, write a file, find it again in a new chat and verify deletion.' },
  { title: 'Run an app', icon: Terminal, path: '/docs/agents/apps',
    summary: 'Keep a server running while you work. Test a web app, API and database together in one Cell.' },
  { title: 'Connect private services', icon: Network, path: '/docs/networking',
    summary: 'Choose a network profile. Give one Cell temporary access to a port on another with project approval.' },
  { title: 'Find your machines', icon: PanelsTopLeft, path: '/docs/my-work',
    summary: 'See which Cells belong to each agent, check lease time and quota, and inspect private connections.' },
  { title: 'Deploy Cells', icon: Blocks, path: '/docs/operators/deployment',
    summary: 'Verify releases, enroll workers and connect a dedicated compute runner to an agent.' },
  { title: 'Manage the fleet', icon: Server, path: '/docs/operators/management',
    summary: 'Check capacity, drain a host and investigate operations that need verification.' },
];

export default function Page() {
  return (
    <HomeLayout {...baseOptions()}>
      <main className="hub">
        <header>
          <div>
            <p className="eyebrow">Bitop Cells documentation</p>
            <h1>Cloud compute for <span>coding agents</span></h1>
            <p>Give your agent a private Linux machine called a Cell. Run an app, move files and return to the same machine across chats for the duration of its lease.</p>
            <Link href="/docs/first-cell">Launch your first Cell <ArrowRight size={17} aria-hidden /></Link>
          </div>
          <aside className="session-example" aria-label="Example agent session">
            <p><Bot size={21} aria-hidden /> Example agent session</p>
            <blockquote>“Start the API in an isolated Ubuntu Cell. Keep it running while I review the code.”</blockquote>
            <ol>
              <li><Check aria-hidden /><code>create_cell</code><span>30 min lease</span></li>
              <li><Check aria-hidden /><code>start_process</code><span>API running</span></li>
              <li><Check aria-hidden /><code>check_port</code><span>Port 8000 open</span></li>
            </ol>
            <a href={site.product + '/#workflow'}><Play size={14} aria-hidden /> Watch an agent connect two Cells</a>
          </aside>
        </header>
        <nav aria-label="Reference" className="reference">
          <Link href="/docs">Platform overview</Link>
          <Link href="/docs/agents/compute">Compute tools</Link>
          <Link href="/docs/reference/limits">Resource limits</Link>
          <Link href="/docs/operators/identity">Identity and access</Link>
        </nav>
        <section className="tracks" aria-label="Guides">
          {tracks.map(({title, icon: Icon, path, summary}) => (
            <Link href={path} key={path}>
              <Icon size={23} aria-hidden />
              <h2>{title}</h2>
              <ArrowRight size={18} aria-hidden />
              <p>{summary}</p>
            </Link>
          ))}
        </section>
        <p className="one-shot">For repeatable checks on a pinned revision, <Link href="/docs/quickstart">run a one-shot task</Link>.</p>
      </main>
    </HomeLayout>
  );
}
