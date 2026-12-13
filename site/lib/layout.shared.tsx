import type { BaseLayoutProps } from 'fumadocs-ui/layouts/shared';
import { site } from './site';

export function baseOptions(): BaseLayoutProps {
  return {
    nav: {
      title: <span className="wordmark"><img src="/mark.svg" width="28" height="28" alt="" />Bitop Cells <span>Docs</span></span>,
      url: '/',
    },
    links: [
      { text: 'Website', url: site.product, external: true },
      { text: 'Open workspace', url: site.work, external: true },
    ],
  };
}
