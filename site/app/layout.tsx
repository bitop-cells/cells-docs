import type { Metadata } from 'next';
import { Provider } from '@/components/provider';
import { site } from '@/lib/site';
import './global.css';

export const metadata: Metadata = {
  metadataBase: new URL(site.docs),
  alternates: { types: { 'text/plain': '/llms.txt' } },
  title: { template: '%s · Bitop Cells docs', default: 'Bitop Cells documentation' },
  description: 'Install Bitop Cells on your own servers, register a Linux worker and give a coding agent private Firecracker microVMs through MCP.',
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
