import { z } from "zod";

import {
  FormActionSchema as Action, FormContentSchema, FormFieldSchema as Field,
  FormLayoutSchema as Layout, FormOptionSchema as Option, FormStateSchema,
} from "./shape";

export { FormContentSchema, FormStateSchema };

// The record editor projects the SDK Form into controls, layout and state.
export const FormMatterSchema = z.record(z.string(), z.any()).optional();

export const FormModeSchema = z.enum(["create", "edit"]).default("create");

export const FormOptionSchema = Option.extend({
  value: z.string(),
});

export const FormHandlerSchema = z.object({
  submit: z.custom<(...args: any[]) => any>(),
  reset: z.custom<(...args: any[]) => any>().optional(),
  cancel: z.custom<(...args: any[]) => any>().optional(),
  delete: z.custom<(...args: any[]) => any>().optional(),
});

// Form elements
export const FormFieldSchema = Field.pick({ id: true, type: true, label: true }).required().extend({
  required: z.boolean(),
  defaultValue: z.string().optional(),
  step: z.number().positive().optional(),
  min: z.number().optional(),
  maxLength: z.number().int().positive().optional(),
  options: z.array(FormOptionSchema).optional(),
});

// Both the Workbench and the TypeScript scaffold use this projection.
export function recordField(field: Pick<z.infer<typeof Field>, "id" | "type" | "label" | "required" | "validation">) {
  const label = field.label ?? field.id;
  return FormFieldSchema.parse({
    ...field,
    label: field.required ? label : label + " (optional)",
    maxLength: field.validation?.maxLength,
  });
}

export const FormActionSchema = z.object({
  id: Action.shape.id.default("submit"),
  type: Action.shape.type.unwrap().readonly(),
  label: Action.shape.label.unwrap(),
  variant: z.enum(["primary", "secondary", "ghost"]),
  options: z.array(FormOptionSchema).optional(),
});

// Form layout
export const FormLayoutSchema = Layout.pick({ title: true, columns: true }).required().extend({
  actions: z.array(FormActionSchema),
});

// Form shape
export const FormShapeSchema = z.object({
  fields: z.array(FormFieldSchema),
  layout: FormLayoutSchema,
  state: FormStateSchema,
});

/**
 * FormFrame - Visual container and contextual elements surrounding a form
 * Provides supplementary information and enhances the form's presentation
 */
export const FormFrameSchema = z.object({
  main: z.union([z.string(), z.any()]).optional(),
  sidebar: z.union([z.string(), z.any()]).optional(),
  footer: z.union([z.string(), z.any()]).optional(),
  header: z.union([z.string(), z.any()]).optional(),
});

/**
 * FormRender - Complete schema for rendering a form with navigation and framing
 * Combines form schema with contextual elements for a complete UI
 */
export const FormRenderSchema = z.object({
  breadcrumbs: z.array(z.any()), // Will reference LinkSchema later
  form: FormShapeSchema,
  frame: FormFrameSchema.optional(),
  title: z.string().optional(),
  description: z.string().optional(),
});

// Type exports
export type FormMatter = z.infer<typeof FormMatterSchema>;
export type FormMode = z.infer<typeof FormModeSchema>;
export type FormContent = z.infer<typeof FormContentSchema>;
export type FormFrame = z.infer<typeof FormFrameSchema>;
export type FormRender = z.infer<typeof FormRenderSchema>;
export type FormOptions = z.infer<typeof FormOptionSchema>;
export type FormHandler = z.infer<typeof FormHandlerSchema>;
export type FormField = z.infer<typeof FormFieldSchema>;
export type FormAction = z.infer<typeof FormActionSchema>;
export type FormLayout = z.infer<typeof FormLayoutSchema>;
export type FormState = z.infer<typeof FormStateSchema>;
export type FormShape = z.infer<typeof FormShapeSchema>;
