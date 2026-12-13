import { createMDX } from 'fumadocs-mdx/next';

export default createMDX()({
  output: 'export',
  poweredByHeader: false,
  images: { unoptimized: true },
});
