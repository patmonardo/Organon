import { z } from 'zod';

import { ButtonShapeSchema as ControlSchema } from './graphics/button';

export { ButtonVariantSchema, ButtonSizeSchema, IconSourceSchema } from './graphics/button';

// Stored SDK Shapes carry identity. Event handlers belong to the React control.
export const ButtonShapeSchema = ControlSchema.omit({ onClick: true }).extend({
  id: z.string(),
  name: z.string().optional(),
});

export type ButtonShape = z.infer<typeof ButtonShapeSchema>;

export function defineButton(config: Partial<ButtonShape> & { id: string; label: string }): ButtonShape {
  return ButtonShapeSchema.parse({
    id: config.id,
    name: config.name,
    variant: config.variant || 'primary',
    label: config.label,
    size: config.size,
    icon: config.icon,
    iconSource: config.iconSource,
    href: config.href,
    disabled: config.disabled ?? false,
    confirmMessage: config.confirmMessage,
    refreshAfterAction: config.refreshAfterAction ?? false,
    srOnly: config.srOnly ?? false,
    customClass: config.customClass
  });
}
