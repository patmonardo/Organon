import { z } from 'zod';

// A Workbench design can be read by the Agent without loading a UI or a Model.
const name = z.string().trim().min(1);
export const WorkbenchSchema = z.strictObject({
  id: name.regex(/^[a-zA-Z][\w.-]*$/),
  title: name,
  description: name.optional(),
  components: z.array(name).min(1).refine(
    keys => new Set(keys).size === keys.length,
    'Each Workbench component must have a distinct name',
  ),
});

export type WorkbenchDesign = z.infer<typeof WorkbenchSchema>;
