import type { application } from '../components';
import type { StudioApi } from '../api.generated';

export const kernelApis = {
  algorithms: 'Direct Compute',
  collections: 'Direct Collect',
  catalog: 'Form Catalog',
  form_eval: 'Form Evaluation',
} as const;

// Studio hosts the catalog. Each Widget belongs to its own Plugin.
// The browser itself is a Studio Widget in the Catalog Plugin.
type WidgetOwner = Extract<typeof application.components[number],
  { section: 'Design' } | { id: 'catalog' | 'logic' | 'model' | 'agent' }>['id'];
type Method = { [P in keyof StudioApi]: `${P}.${keyof StudioApi[P] & string}` }[keyof StudioApi];

// Type-only imports keep the Server Functions out of the browser declaration.
type Actions = {
  baseframe: typeof import('../(controller)/baseframe/actions');
  logicframe: typeof import('../(controller)/logicframe/actions');
  metaframe: typeof import('../(controller)/metaframe/actions');
};
type ServerAction = { [F in keyof Actions]: `${F}.${keyof Actions[F] & string}` }[keyof Actions];
type Interaction = { event: string; target: 'local' | ServerAction };

// A serializable design. Server action names document the bindings in TSX.
// The catalog never dispatches an action by name.
export type Widget = {
  monitored?: true;
  id: string;
  owner: WidgetOwner;
  name: string;
  question: string;
  query: string;
  model: { input: string; mode: 'Kernel' | 'Studio' | 'Maxima' | 'Export' };
  view: { file: string; component: string };
  controller: readonly [Interaction, ...Interaction[]];
  try: string;
  evidence: string;
  related: readonly Method[];
};
