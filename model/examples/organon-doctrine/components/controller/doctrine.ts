import { ProposalSchema, SortSchema } from '@data/schema/doctrine';
import type { RecordActions } from '@graphics/form/record';
import { evaluate } from '@model/doctrine';
import { DoctrineView } from '@view/doctrine';

export class DoctrineController {
  static async prepare(provides: unknown, actions: RecordActions) {
    const input = ProposalSchema.safeParse({ provides: provides ?? SortSchema.options[0] });
    if (!input.success) return { error: 'Select a declared sort.' } as const;
    const form = await new DoctrineView(input.data).display('edit', 'jsx', actions);
    if (form.status === 'error') return { error: form.message } as const;
    try {
      const result = await evaluate('review', input.data);
      return { sort: input.data.provides, form: form.data, result };
    } catch (error) {
      console.error(error);
      return { error: 'Kernel review failed. Check the Doctrine scaffold and server log.' } as const;
    }
  }
}
