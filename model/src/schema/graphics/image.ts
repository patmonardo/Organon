import { z } from 'zod';

export const ImageSizeSchema = z.object({
  width: z.int().positive(),
  height: z.int().positive(),
  aspectRatio: z.string().optional(),
});

// Images have their own Shape. An image does not require form fields or actions.
export const ImageShapeSchema = z.object({
  src: z.union([z.string().regex(/^\/(?![\/\\])[^\\]+$/), z.url({ protocol: /^https?$/ })]),
  alt: z.string(),
  size: ImageSizeSchema,
  format: z.enum(['png', 'jpg', 'webp', 'svg', 'gif']).optional(),
  fit: z.enum(['cover', 'contain', 'fill', 'none']).default('cover'),
  position: z.enum(['center', 'top', 'bottom', 'left', 'right']).default('center'),
  loading: z.enum(['eager', 'lazy']).default('lazy'),
  quality: z.int().min(1).max(100).default(75),
});

export type ImageSize = z.infer<typeof ImageSizeSchema>;
export type ImageShape = z.infer<typeof ImageShapeSchema>;
