import { z } from 'zod';
import { FormLayoutSchema, FormShapeSchema } from './shape';
import { LinkSchema, LinkShapeSchema, type LinkShape, pageLink } from './link';

const ListTypeSchema = z.enum(['linear', 'grid', 'hierarchical']);

export const ListItemSchema = z.object({
  id: z.string(),
  content: z.record(z.string(), z.any()),
  relations: z.array(LinkShapeSchema).optional(),
});

export const ListLayoutSchema = FormLayoutSchema.extend({
  type: ListTypeSchema.default('linear'),
  compact: z.boolean().optional(),
  zebra: z.boolean().optional(),
  borderless: z.boolean().optional(),
});

// List navigation options
export const ListNavigationSchema = z.object({
  search: z.boolean().optional(),
  pagination: z.boolean().optional(),
  pageSize: z.int().positive().optional(),
  creation: z.boolean().optional(),
  filter: z.boolean().optional(),
  sort: z.boolean().optional(),
});

export const ListShapeSchema = FormShapeSchema.extend({
  type: z.literal('list').default('list'),
  items: z.array(ListItemSchema),
  layout: ListLayoutSchema,
  navigation: ListNavigationSchema.optional(),
  relations: z.array(LinkShapeSchema).optional(),
});

// Export types
export type ListItem = z.infer<typeof ListItemSchema>;
export type ListLayout = z.infer<typeof ListLayoutSchema>;
export type ListNavigation = z.infer<typeof ListNavigationSchema>;
export type ListShape = z.infer<typeof ListShapeSchema>;

// The display projection has flat page links and an unambiguous key per row.
export const DisplayListItemSchema = ListItemSchema.extend({
  id: ListItemSchema.shape.id.min(1),
  content: z.record(z.string(), z.unknown()),
  relations: z.array(LinkSchema).optional(),
});

export const DisplayListLayoutSchema = z.object({
  type: ListTypeSchema,
  spacing: z.enum(['compact', 'normal', 'relaxed']).optional(),
  alignment: z.enum(['start', 'center', 'end']).optional(),
});

export const DisplayListSchema = z.object({
  label: z.string().trim().min(1).optional(),
  items: z.array(DisplayListItemSchema).refine(items =>
    new Set(items.map(item => item.id)).size === items.length, 'Duplicate list item id'),
  layout: DisplayListLayoutSchema,
  navigation: ListNavigationSchema.omit({ filter: true, sort: true }).optional(),
  relations: z.array(LinkSchema).optional(),
});

export type DisplayListItem = z.infer<typeof DisplayListItemSchema>;
export type DisplayList = z.infer<typeof DisplayListSchema>;

function enabledLinks(links?: LinkShape[]) {
  return links?.filter(link => !link.layout.disabled).map(pageLink);
}

export function displayList(list: ListShape | DisplayList): DisplayList {
  return DisplayListSchema.parse('id' in list ? {
    label: list.title || list.name,
    layout: { type: list.layout.type, spacing: list.layout.compact ? 'compact' : undefined },
    navigation: list.navigation,
    relations: enabledLinks(list.relations),
    items: list.items.map(item => ({ ...item, relations: enabledLinks(item.relations) })),
  } : list);
}
