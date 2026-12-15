'use client';

import { ImageZoom, type ImageZoomProps } from 'fumadocs-ui/components/image-zoom';
import type { ComponentPropsWithoutRef } from 'react';

export type DocsImageProps = Omit<ImageZoomProps, 'src' | 'width' | 'height'> & {
  src?: ImageZoomProps['src'];
  width?: number | `${number}`;
  height?: number | `${number}`;
};

export function DocsImage({
  src,
  alt = '',
  width,
  height,
  className,
  title,
  caption,
  loading,
  decoding,
  zoomInProps,
  rmiz,
  children,
  ...rest
}: DocsImageProps) {
  if (!src) return null;

  const mergedClassName = className ? `rounded-xl ${className}` : 'rounded-xl';

  // String URLs without explicit dimensions cannot be passed directly to next/image.
  // Rendering a native <img> as ImageZoom's child preserves Lightbox zoom, captions,
  // keyboard focus and static export compatibility.
  if (typeof src === 'string' && (!width || !height)) {
    const imgProps: ComponentPropsWithoutRef<'img'> = {
      src,
      alt,
      title,
      loading,
      decoding,
      className: mergedClassName,
    };

    return (
      <ImageZoom
        src={src}
        alt={alt}
        title={title}
        caption={caption}
        zoomInProps={zoomInProps}
        rmiz={rmiz}
      >
        {children ?? <img {...imgProps} />}
      </ImageZoom>
    );
  }

  return (
    <ImageZoom
      src={src}
      alt={alt}
      width={width}
      height={height}
      title={title}
      caption={caption}
      loading={loading}
      decoding={decoding}
      className={mergedClassName}
      zoomInProps={zoomInProps}
      rmiz={rmiz}
      {...rest}
    >
      {children}
    </ImageZoom>
  );
}
