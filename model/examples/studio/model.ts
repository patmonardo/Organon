import { z } from 'zod';
import type { Idea } from '../../src/sdsl/idea';
import { inspectorRead, PluginName } from '../../src/sdsl/plugin-api';

export const model = {
  kind: 'specialized', section: 'System', id: 'model',
  controller: 'ModelerController', name: 'Model', route: '/model',
} satisfies Idea['components'][number];

const inspection = z.object({
  id: PluginName, name: z.string(), href: z.string(), kind: z.string(), summary: z.string(),
  mvc: z.array(z.object({
    role: z.enum(['Model', 'View', 'Controller']), file: z.string(), symbol: z.string().nullable(),
    line: z.int().positive().nullable(), generated: z.boolean().nullable(),
  })),
  methods: z.array(z.object({ id: z.string(), description: z.string() })),
  components: z.array(z.object({ id: z.string(), href: z.string(), name: z.string() })),
});
export type Inspection = z.infer<typeof inspection>;

export const modelOperations = {
  inspect: inspectorRead('Studio', 'Inspect an installed Plugin’s MVC classes, local Components and API methods.',
    z.strictObject({ plugin: PluginName }), inspection.nullable(), { plugin: 'model' }),
};
