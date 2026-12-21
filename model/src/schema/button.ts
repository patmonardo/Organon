import { z } from 'zod';

export const ButtonVariantSchema = z.enum(['primary', 'secondary', 'ghost', 'danger']);
export const ButtonSizeSchema = z.enum(['sm', 'md', 'lg']).default('md');
export const IconSourceSchema = z.enum(['heroicons', 'custom']).default('heroicons');

const ButtonProperties = z.object({
  variant: ButtonVariantSchema,
  size: ButtonSizeSchema.optional(),
  icon: z.string().optional(),
  iconSource: IconSourceSchema.optional(),
  label: z.string(),
  href: z.string().optional(),
  disabled: z.boolean().optional().default(false),
  confirmMessage: z.string().optional(),
  refreshAfterAction: z.boolean().optional().default(false),
  srOnly: z.boolean().optional().default(false),
  customClass: z.string().optional()
});

// Identity belongs to the SDK declaration. A callback only exists on a bound control.
export const ButtonShapeSchema = ButtonProperties.extend({
  id: z.string(),
  name: z.string().optional(),
});
export type ButtonShape = z.infer<typeof ButtonShapeSchema>;

export const ButtonControlSchema = ButtonProperties.extend({
  onClick: z.custom<(event: any) => Promise<void> | void>(value => typeof value === 'function').optional(),
});
export type ButtonControl = z.infer<typeof ButtonControlSchema>;

export function defineButton(config: Partial<ButtonShape> & { id: string; label: string }): ButtonShape {
  return ButtonShapeSchema.parse({ ...config, variant: config.variant ?? 'primary' });
}

export function defineButtonControl(config: Partial<ButtonControl>): ButtonControl {
  return ButtonControlSchema.parse({
    ...config, variant: config.variant ?? 'primary', label: config.label ?? 'Button',
  });
}
