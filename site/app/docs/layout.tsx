import { source } from '@/lib/source';
import { baseOptions } from '@/lib/layout.shared';
import { DocsLayout } from 'fumadocs-ui/layouts/docs';
import {
  BookOpen,
  CheckCircle2,
  Cpu,
  Rocket,
  Server,
} from 'lucide-react';

const DOC_TABS = [
  {
    title: 'Start here',
    description: 'Overview, architecture & first Cell',
    url: '/docs',
    icon: <Rocket className="size-4 shrink-0" />,
    urls: new Set([
      '/docs',
      '/docs/how-it-works',
      '/docs/operators/installation',
      '/docs/operators/hosts',
      '/docs/first-cell',
    ]),
  },
  {
    title: 'Work in a Cell',
    description: 'Agents, container Cells, services & My work',
    url: '/docs/agents/compute',
    icon: <Cpu className="size-4 shrink-0" />,
    urls: new Set([
      '/docs/agents/compute',
      '/docs/agents/sdk',
      '/docs/agents/apps',
      '/docs/agents/project-app',
      '/docs/guides/container-cells',
      '/docs/guides/long-running-services',
      '/docs/networking',
      '/docs/my-work',
    ]),
  },
  {
    title: 'Operate your cloud',
    description: 'Admin console, multi-region mesh & backups',
    url: '/docs/operators/cloud-platform',
    icon: <Server className="size-4 shrink-0" />,
    urls: new Set([
      '/docs/operators/cloud-platform',
      '/docs/operators/multi-region',
      '/docs/operators/deployment',
      '/docs/operators/identity',
      '/docs/operators/management',
      '/docs/operators/troubleshooting',
      '/docs/operators/backup',
    ]),
  },
  {
    title: 'Approved tasks',
    description: 'One-shot reviewed plans & recovery',
    url: '/docs/quickstart',
    icon: <CheckCircle2 className="size-4 shrink-0" />,
    urls: new Set([
      '/docs/quickstart',
      '/docs/agents/mcp',
      '/docs/agents/projects',
      '/docs/tasks/lifecycle',
      '/docs/tasks/recovery',
    ]),
  },
  {
    title: 'Reference',
    description: 'CLI, private API, config & limits',
    url: '/docs/reference/cli',
    icon: <BookOpen className="size-4 shrink-0" />,
    urls: new Set([
      '/docs/reference/configuration',
      '/docs/reference/cli',
      '/docs/reference/api',
      '/docs/reference/limits',
      '/docs/reference/agent-docs',
    ]),
  },
];

export default function Layout({ children }: LayoutProps<'/docs'>) {
  return (
    <DocsLayout
      tree={source.getPageTree()}
      sidebar={{ tabs: DOC_TABS }}
      {...baseOptions()}
    >
      {children}
    </DocsLayout>
  );
}
