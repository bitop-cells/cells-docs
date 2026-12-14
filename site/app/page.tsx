import Link from 'next/link';
import { ArrowRight, Blocks, Cpu, FileCheck2, Server, Terminal } from 'lucide-react';
import { HomeLayout } from 'fumadocs-ui/layouts/home';
import { baseOptions } from '@/lib/layout.shared';

export const metadata = { alternates: { canonical: '/' } };

const tracks = [
  { title: 'Launch your first Cell', icon: Cpu, path: '/docs/first-cell',
    summary: 'Ask your coding agent to launch a Linux VM, write a file, reconnect from another chat and verify deletion.' },
  { title: 'Run an app', icon: Terminal, path: '/docs/agents/apps',
    summary: 'Start a server, check its response and connect an API to a database inside one Cell.' },
  { title: 'Find your machines', icon: FileCheck2, path: '/docs/my-work',
    summary: 'Check assignments and quota in My work, then ask your agent for live status.' },
  { title: 'Deploy Cells', icon: Blocks, path: '/docs/operators/deployment',
    summary: 'Verify releases, enroll workers and connect a dedicated compute runner.' },
  { title: 'Manage the fleet', icon: Server, path: '/docs/operators/management',
    summary: 'Check capacity, drain a host and investigate uncertain operations.' },
];

export default function Page() {
  return (
    <HomeLayout {...baseOptions()}>
      <main className="hub">
        <header>
          <p className="eyebrow">Documentation</p>
          <h1>Bitop Cells</h1>
          <p>A private cloud for coding agents. Launch a machine on demand, keep services running between calls or submit a repeatable task.</p>
          <Link href="/docs">How Cells works <ArrowRight size={17} /></Link>
        </header>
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
        <nav aria-label="Reference" className="reference">
          <Link href="/docs/agents/compute">Compute tools</Link>
          <Link href="/docs/networking">Networking</Link>
          <Link href="/docs/quickstart">Task quickstart</Link>
          <Link href="/docs/reference/limits">Resource limits</Link>
        </nav>
      </main>
    </HomeLayout>
  );
}
