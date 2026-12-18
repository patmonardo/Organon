import { z } from 'zod';

export const LinkSchema = z.object({
  label: z.string().trim().min(1),
  href: z.string().trim().min(1).refine(value => {
    if (/[\u0000-\u001f\\]/.test(value) || value.startsWith('//')) return false;
    const url = URL.parse(value, 'https://dashboard.local/');
    return url !== null && ['http:', 'https:', 'mailto:', 'tel:'].includes(url.protocol);
  }, 'Expected a page, web address, email or telephone link'),
  active: z.boolean().optional(),
  relation: z.enum(['navigate', 'action', 'reference']).optional(),
  icon: z.enum(['pencil', 'trash', 'plus', 'arrow', 'code', 'table', 'trace']).optional(),
});

export type Link = z.infer<typeof LinkSchema>;
export type BreadcrumbItem = Link;

export const BreadcrumbSchema = z.object({
  path: z.array(LinkSchema),
  separator: z.string().optional().default('/'),
  font: z.string().optional(),
});

export type Breadcrumb = z.infer<typeof BreadcrumbSchema>;
