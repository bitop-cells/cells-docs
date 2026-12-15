import Link from 'next/link';
import { ArrowRight, Blocks, Bot, Check, Cpu, Download, Network, PanelsTopLeft, Play, Server, ServerCog, Terminal } from 'lucide-react';
import { HomeLayout } from 'fumadocs-ui/layouts/home';
import { baseOptions } from '@/lib/layout.shared';
import { site } from '@/lib/site';

export const metadata = { alternates: { canonical: '/', types: { 'text/plain': '/llms.txt' } } };

const tracks = [
  { title: 'Install Bitop Cells', icon: Download, path: '/docs/operators/installation',
    summary: 'Build from source, start the controller with PostgreSQL and create your own fleet credentials.' },
  { title: 'Register a worker', icon: ServerCog, path: '/docs/operators/hosts',
    summary: 'Prepare a Linux host with KVM, verify its outbound link and connect a coding agent through MCP.' },
  { title: 'Launch your first Cell', icon: Cpu, path: '/docs/first-cell',
    summary: 'Ask your agent to launch Ubuntu, write a file, find it again in a new chat and verify deletion.' },
  { title: 'Run an app', icon: Terminal, path: '/docs/agents/apps',
    summary: 'Keep a server running while you work. Test a web app, API and database together in one Cell.' },
  { title: 'Connect private services', icon: Network, path: '/docs/networking',
    summary: 'Choose a network profile. Give one Cell temporary access to a port on another with project approval.' },
  { title: 'Find your machines', icon: PanelsTopLeft, path: '/docs/my-work',
    summary: 'See which Cells belong to each agent, check lease time and quota, and inspect private connections.' },
  { title: 'Deploy and upgrade', icon: Blocks, path: '/docs/operators/deployment',
    summary: 'Verify releases, add optional services and roll back a change while preserving the ledger.' },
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
            <h1>Your cloud for <span>coding agents</span></h1>
            <p>Host Bitop Cells on your own servers. Your agent can launch a private Linux microVM, run an app and return to the same machine in a new chat.</p>
            <div className="start">
              <Link href="/docs/operators/installation">Install Bitop Cells <ArrowRight size={17} aria-hidden /></Link>
              <Link href="/docs/first-cell">Launch your first Cell</Link>
            </div>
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
        <p className="one-shot">For coding agents, use the <a href="/llms.txt">guide index</a> or the <a href="/llms-full.txt">complete Markdown manual</a>.</p>
      </main>
    </HomeLayout>
  );
}
