import { loader } from 'fumadocs-core/source';
import { defineDocs } from 'fumadocs-mdx/macro';
import { metaSchema, pageSchema } from 'fumadocs-core/source/schema';

const docs = defineDocs({
  dir: 'content/docs',
  docs: {
    schema: pageSchema,
    postprocess: {
      includeProcessedMarkdown: {
        headingIds: false,
        mdxAsPlaceholder: [
          'Steps', 'Step', 'Callout', 'Cards', 'Card', 'img', 'ImageZoom', 'DocsWalkthrough',
          'Tabs', 'Tab', 'Accordion', 'Accordions', 'Files', 'Folder', 'File',
        ],
      },
    },
  },
  meta: {
    schema: metaSchema,
  },
});

export const source = loader(
  {
    docs: docs.toFumadocsSource(),
  },
  {
    baseUrl: "/docs",
  },
);
