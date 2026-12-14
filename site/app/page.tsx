import Link from 'next/link';
import { ArrowRight, Blocks, Cpu, FileCheck2, Server, Terminal } from 'lucide-react';
import { HomeLayout } from 'fumadocs-ui/layouts/home';
import { baseOptions } from '@/lib/layout.shared';

export const metadata = { alternates: { canonical: '/' } };

const tracks = [
  { title: 'Give an agent its own Cell', icon: Cpu, path: '/docs/agents/compute',
    summary: 'Opt-in pilot. A local agent launches, uses and deletes an offline 1 vCPU Cell on demand. It needs a dedicated trusted runner and a compatible controller and launcher.' },
  { title: 'Submit a task', icon: Terminal, path: '/docs/quickstart',
    summary: 'Walk your agent through its first run, from plan digest to verified cleanup.' },
  { title: 'Review results', icon: FileCheck2, path: '/docs/my-work',
    summary: 'Find a task in My work, inspect the last lines of a log and save a text result.' },
  { title: 'Connect an agent', icon: Blocks, path: '/docs/agents/mcp',
    summary: 'Configure the MCP submitter and check inputs for all five task tools.' },
  { title: 'Operate Cells', icon: Server, path: '/docs/operators/deployment',
    summary: 'Prepare a private executor, approve a project and map a personal account.' },
];

export default function Page() {
  return (
    <HomeLayout {...baseOptions()}>
      <main className="hub">
        <header>
          <p className="eyebrow">Documentation</p>
          <h1>Bitop Cells</h1>
          <p>Give a local agent its own disposable microVM, or hand it an approved project to run. Follow supported tasks and check the results from your own workspace.</p>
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
          <Link href="/docs/tasks/lifecycle">Task states</Link>
          <Link href="/docs/tasks/recovery">Troubleshooting</Link>
          <Link href="/docs/reference/limits">Resource limits</Link>
        </nav>
      </main>
    </HomeLayout>
  );
}
