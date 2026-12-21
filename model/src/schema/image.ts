import { z } from 'zod';
import { FormShapeSchema } from './shape';

export const ImageSizeSchema = z.object({
  width: z.number().or(z.enum(['auto', 'full'])),
  height: z.number().or(z.enum(['auto', 'full'])),
  aspectRatio: z.string().optional()
});

const ImageProperties = z.object({
  src: z.string().url(),
  alt: z.string(),
  size: ImageSizeSchema,
  format: z.enum(['png', 'jpg', 'webp', 'svg', 'gif']).optional(),
  fit: z.enum(['cover', 'contain', 'fill', 'none']).default('cover'),
  position: z.enum(['center', 'top', 'bottom', 'left', 'right']).default('center'),
  loading: z.enum(['eager', 'lazy']).default('lazy'),
  quality: z.number().min(1).max(100).default(75)
});

export const ImageShapeSchema = FormShapeSchema.extend(ImageProperties.shape);

// A rendered avatar needs concrete pixel dimensions and can use a local asset.
export const AvatarSchema = ImageProperties.extend({
  src: z.union([z.string().regex(/^\/(?![\/\\])[^\\]+$/), z.url({ protocol: /^https?$/ })]),
  size: ImageSizeSchema.extend({ width: z.int().positive(), height: z.int().positive() }),
  quality: z.int().min(1).max(100).default(75),
});
export type AvatarShape = z.infer<typeof AvatarSchema>;

export type ImageSize = z.infer<typeof ImageSizeSchema>;
export type ImageShape = z.infer<typeof ImageShapeSchema>;
