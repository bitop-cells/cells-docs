import { DocsBody, DocsDescription, DocsPage, DocsTitle } from 'fumadocs-ui/layouts/docs/page';
import components, { createRelativeLink } from 'fumadocs-ui/mdx';
import { notFound } from 'next/navigation';
import type { Metadata } from 'next';
import { source } from '@/lib/source';
import { site } from '@/lib/site';

type Props = PageProps<'/docs/[[...slug]]'>;

async function lookup({ params }: Props) {
  const page = source.getPage((await params).slug);
  if (!page) notFound();
  return page;
}

export default async function Page(props: Props) {
  const page = await lookup(props);
  const Body = page.data.body;
  return (
    <DocsPage toc={page.data.toc}>
      <DocsTitle>{page.data.title}</DocsTitle>
      <DocsDescription>{page.data.description}</DocsDescription>
      <DocsBody>
        <Body components={{
          ...components,
          a: createRelativeLink(source, page),
          MyWork: () => <a href={site.work}>My work</a>,
        }} />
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
    alternates: { canonical: page.url },
  };
}
