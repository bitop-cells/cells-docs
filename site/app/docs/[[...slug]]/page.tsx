import { Lightbox } from 'fumadocs-ui/components/image-zoom';
import { DocsBody, DocsDescription, DocsPage, DocsTitle, MarkdownCopyButton } from 'fumadocs-ui/layouts/docs/page';
import { createRelativeLink } from 'fumadocs-ui/mdx';
import { notFound } from 'next/navigation';
import type { Metadata } from 'next';
import type { ComponentProps } from 'react';
import { getMDXComponents } from '@/components/mdx-components';
import { source } from '@/lib/source';
import { markdownPath } from '@/lib/manual';

type Props = PageProps<'/docs/[[...slug]]'>;

async function lookup({ params }: Props) {
  const page = source.getPage((await params).slug);
  if (!page) notFound();
  return page;
}

export default async function Page(props: Props) {
  const page = await lookup(props);
  const Body = page.data.body;
  const GuideLink = createRelativeLink(source, page);
  function Link(props: ComponentProps<'a'>) {
    // Text exports have no Next.js page tree to prefetch or navigate to.
    if (props.href && /^\/llms?(?:-full)?\.txt$/.test(props.href)) {
      return <a {...props} type="text/plain" />;
    }
    return <GuideLink {...props} />;
  }
  return (
    <DocsPage toc={page.data.toc}>
      <DocsTitle>{page.data.title}</DocsTitle>
      <DocsDescription>{page.data.description}</DocsDescription>
      <div className="flex flex-wrap items-center gap-x-4 gap-y-2 text-sm text-fd-muted-foreground">
        <MarkdownCopyButton markdownUrl={markdownPath(page)} />
        <a className="underline underline-offset-4 hover:text-fd-foreground"
           href={markdownPath(page)} type="text/markdown">View Markdown</a>
      </div>
      <DocsBody>
        <Lightbox>
          <Body components={getMDXComponents({ a: Link })} />
        </Lightbox>
      </DocsBody>
    </DocsPage>
  );
}

export function generateStaticParams() {
  return source.generateParams();
}

export async function generateMetadata(props: Props): Promise<Metadata> {
  const page = await lookup(props);
  return {
    title: page.data.title,
    description: page.data.description,
    alternates: {
      canonical: page.url,
      types: { 'text/markdown': markdownPath(page), 'text/plain': '/llms.txt' },
    },
  };
}
