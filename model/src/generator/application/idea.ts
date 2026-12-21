import { IdeaSchema, type Idea } from '../../sdsl/idea';
import type { RecordStore } from '../component/record-model';
import { bindRecord } from '../scaffold/record';

// Bind an Application in memory. Rebuilding a revised Idea leaves existing callers intact.
export function generateApplication(input: Idea, stores: Record<string, RecordStore>) {
  const idea = IdeaSchema.parse(input);
  const providers = new Map(Object.entries(stores));
  const forms = new Map(idea.forms.map(form => {
    const id = form.record.id;
    const store = providers.get(id);
    if (!store) throw new Error(`Missing store for Form "${id}"`);
    return [id, bindRecord(form, store)] as const;
  }));
  const design = { id: idea.id, name: idea.name, forms: Array.from(forms.values(), form => form.design) };
  function form(id: string) {
    const component = forms.get(id);
    if (!component) throw new Error(`Unknown Form "${id}" in Application "${idea.id}"`);
    return component;
  }
  return { design, form };
}
