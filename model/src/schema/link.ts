import { z } from 'zod';
import { FormLayoutSchema, FormShapeSchema } from './shape';

// Link types
export const LinkTypeSchema = z.enum([
  'action',    // Triggers a function
  'navigate',  // Internal navigation
  'external',  // External link
  'reference', // Reference to another entity
]);

// Link variants for styling
export const LinkVariantSchema = z.enum([
  'primary',
  'secondary',
  'ghost',
  'danger',
  'button',
  'buttonSecondary',
  'buttonGhost',
  'buttonDanger',
]);

// Link sizes
export const LinkSizeSchema = z.enum([
  'small',
  'medium',
  'large',
]);

// Link schema
export const LinkLayoutSchema = FormLayoutSchema.extend({
  id: z.string(),
  label: z.string(),
  href: z.string().optional(),
  icon: z.string().optional(),
  relation: z.string().optional(),
  variant: LinkVariantSchema.optional().default('primary'),
  size: LinkSizeSchema.optional().default('medium'),
  disabled: z.boolean().optional().default(false),
  target: z.string().optional(),
  className: z.string().optional(),
});

export const LinkShapeSchema = FormShapeSchema.extend({
  type: LinkTypeSchema.optional().default('navigate'),
  layout: LinkLayoutSchema
});

export type LinkShape = z.infer<typeof LinkShapeSchema>;

// Page links have a concrete, validated destination.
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

export function pageLink(link: Link | LinkShape): Link {
  if (!('layout' in link)) return link;
  const { href, label, icon, relation } = link.layout;
  const icons: Record<string, Link['icon']> = {
    edit: 'pencil', delete: 'trash', create: 'plus', view: 'arrow',
    pencil: 'pencil', trash: 'trash', plus: 'plus', eye: 'arrow',
    code: 'code', table: 'table', trace: 'trace', arrow: 'arrow',
  };
  return {
    label, href: href ?? '#',
    icon: icons[icon ?? relation ?? ''],
    relation: link.type === 'external' || link.type === 'reference' ? 'reference'
      : link.type === 'action' || relation === 'create' ? 'action' : 'navigate',
  };
}
