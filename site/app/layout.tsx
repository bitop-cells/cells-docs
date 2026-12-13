import type { Metadata } from 'next';
import { Provider } from '@/components/provider';
import { site } from '@/lib/site';
import './global.css';

export const metadata: Metadata = {
  metadataBase: new URL(site.docs),
  title: { template: '%s · Bitop Cells docs', default: 'Bitop Cells documentation' },
  description: 'Run approved projects in disposable microVMs, review your agent’s results and operate a private Cells deployment.',
  icons: { icon: ['/favicon.ico', '/favicon.svg'], apple: '/apple-touch-icon.png' },
  openGraph: { type: 'website', siteName: 'Bitop Cells docs', images: ['/og.png'] },
};

export default function Layout({ children }: LayoutProps<'/'>) {
  return (
    <html lang="en" suppressHydrationWarning>
      <body className="flex min-h-screen flex-col">
        <Provider>{children}</Provider>
      </body>
    </html>
  );
}
