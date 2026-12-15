import { Accordion, Accordions } from 'fumadocs-ui/components/accordion';
import { File, Files, Folder } from 'fumadocs-ui/components/files';
import { Step, Steps } from 'fumadocs-ui/components/steps';
import { Tab, Tabs } from 'fumadocs-ui/components/tabs';
import defaultMdxComponents from 'fumadocs-ui/mdx';
import type { MDXComponents } from 'mdx/types';
import { DocsImage, type DocsImageProps } from '@/components/docs-image';
import { DocsWalkthrough } from '@/components/docs-walkthrough';

export function getMDXComponents(components?: MDXComponents): MDXComponents {
  return {
    ...defaultMdxComponents,
    img: (props) => <DocsImage {...(props as unknown as DocsImageProps)} />,
    ImageZoom: DocsImage,
    DocsWalkthrough,
    Steps,
    Step,
    Tabs,
    Tab,
    Accordions,
    Accordion,
    Files,
    File,
    Folder,
    ...components,
  };
}
