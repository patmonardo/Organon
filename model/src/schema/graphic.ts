import { z } from 'zod';

const title = z.string().trim().min(1);
export const ChartShapeSchema = z.object({
  type: z.literal('chart'),
  title,
  series: z.array(z.object({ label: title, value: z.number() })).min(1),
});

export const MermaidShapeSchema = z.object({
  type: z.literal('mermaid'),
  title,
  description: title,
  source: z.string().trim().max(20000).regex(/^(flowchart|graph)\s/),
});

// The author supplies the notation and the corresponding TeX. Neither is a proof.
export const MathShapeSchema = z.object({
  type: z.literal('math'),
  title,
  tex: z.string().trim().min(1).max(4096),
  hol: title.optional(),
});

export const GraphicShapeSchema = z.discriminatedUnion('type', [
  ChartShapeSchema, MermaidShapeSchema, MathShapeSchema,
]);
export type ChartShape = z.infer<typeof ChartShapeSchema>;
export type MermaidShape = z.infer<typeof MermaidShapeSchema>;
export type MathShape = z.infer<typeof MathShapeSchema>;
export type GraphicShape = z.infer<typeof GraphicShapeSchema>;
