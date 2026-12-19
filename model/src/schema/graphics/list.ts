import { z } from 'zod';
import { LinkSchema } from './link';

export const ListItemSchema = z.object({
  id: z.string().min(1),
  content: z.record(z.string(), z.unknown()),
  relations: z.array(LinkSchema).optional(),
});

export const ListLayoutSchema = z.object({
  type: z.enum(['linear', 'grid', 'hierarchical']),
  spacing: z.enum(['compact', 'normal', 'relaxed']).optional(),
  alignment: z.enum(['start', 'center', 'end']).optional(),
});

export const ListShapeSchema = z.object({
  label: z.string().trim().min(1).optional(),
  items: z.array(ListItemSchema).refine(items =>
    new Set(items.map(item => item.id)).size === items.length, 'Duplicate list item id'),
  layout: ListLayoutSchema,
  navigation: z.object({
    search: z.boolean().optional(),
    pagination: z.boolean().optional(),
    pageSize: z.int().positive().optional(),
    creation: z.boolean().optional(),
  }).optional(),
  relations: z.array(LinkSchema).optional(),
});

export type ListItem = z.infer<typeof ListItemSchema>;
export type ListShape = z.infer<typeof ListShapeSchema>;
