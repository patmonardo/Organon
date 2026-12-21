import { storedRecords } from '../component/record-model';
import type { RecordComponent, RelationComponent } from '../../sdsl/idea';

// Quote all data. Only validated module names and section names enter the templates.
export function literal(value: unknown, indent = ''): string {
  if (!value || typeof value !== 'object') return JSON.stringify(value);
  const array = Array.isArray(value);
  const [start, end] = array ? ['[', ']'] : ['{', '}'];
  const entries = Object.entries(value).filter(([, v]) => v !== undefined);
  const parts = entries.map(([key, v]) => {
    const name = /^[a-zA-Z][a-zA-Z0-9_]*$/.test(key) ? key : '[' + JSON.stringify(key) + ']';
    return (array ? '' : name + ': ') + literal(v, indent + '  ');
  });
  const line = start + parts.join(', ') + end;
  if (indent.length + line.length < 115 && !line.includes('\n')) return line;
  return start + '\n' + parts.map(part => indent + '  ' + part + ',').join('\n') + '\n' + indent + end;
}

export function recordSources({ id, route, record, view, store }: RecordComponent) {
  const base = 'app/(controller)' + route;
  return {
    [`app/model/${id}.ts`]: `import { homedir } from 'node:os';
import { join } from 'node:path';
import type { BusinessForm } from '@sdk/sdsl/idea';
import { jsonStore } from '@sdk/generator/component/json-store';
import { recordModel } from '@sdk/generator/component/record-model';

export type Row = {
  id: string;
${record.features.map(f => `  ${f.id}: string;`).join('\n')}
};

export const form = ${literal({ route, record, view })} satisfies BusinessForm;

const root = process.env.XDG_DATA_HOME || join(homedir(), '.local', 'share');
const initial: Row[] = ${literal(storedRecords(record, store.initial))};
export const store = jsonStore(join(root, 'organon', '${store.directory}', '${id}.json'), initial);
export const model = recordModel(form.record, store);
`,
    [`app/view/${id}.ts`]: `import { createElement } from 'react';
import { recordDesign } from '@sdk/generator/template/record';
import type { RecordScreen } from '@sdk/generator/component/record-controller';
import { RecordPage, type RecordActions } from '@sdk/ui/record/page';
import { form, store } from '../model/${id}';

export const design = recordDesign(form);

export function View({ page, handlers }: { page: RecordScreen; handlers: RecordActions }) {
  return createElement(RecordPage, { design, storeLabel: store.label, page, handlers });
}
`,
    [`app/controller/${id}.ts`]: `import { recordController } from '@sdk/generator/component/record-controller';
import { model } from '../model/${id}';
import { View } from '../view/${id}';

export const controller = recordController(model, View);
`,
    [base + '/[[...path]]/page.ts']: `import { notFound } from 'next/navigation';
import { application } from '@/components';
import { controller } from '@/controller/${id}';
import { save, remove, cancel } from '../actions';

export const metadata = { title: ${literal(record.title)} + ' · ' + application.name };

export default async function Page({ params, searchParams }: {
  params: Promise<{ path?: string[] }>;
  searchParams: Promise<{ query?: string; page?: string }>;
}) {
  const { path } = await params;
  const { query, page } = await searchParams;
  return controller.render({ path, query, page }, { save, remove, cancel }) ?? notFound();
}
`,
    [base + '/actions.ts']: `'use server';

import { redirect } from 'next/navigation';
import { revalidatePath } from 'next/cache';
import type { RecordDraft } from '@sdk/ui/form/record';
import { controller } from '@/controller/${id}';
import { form } from '@/model/${id}';

export async function save(id: string | null, _draft: RecordDraft, data: FormData) {
  const result = controller.save(id, data);
  if (!result.ok) return result.draft;
  revalidatePath(form.route, 'layout');
  redirect(form.route + '/' + result.id);
}

export async function remove(id: string) {
  controller.remove(id);
  revalidatePath(form.route, 'layout');
  redirect(form.route);
}

export async function cancel() {
  redirect(form.route);
}
`,
    [base + '/context/route.ts']: `import { recordContext } from '@sdk/sdsl/record-context';
import { application } from '@/components';
import { form } from '@/model/${id}';
import { design } from '@/view/${id}';

export function GET() {
  return Response.json({ application, component: design, context: recordContext(form.record) });
}
`,
  };
}

export function relationSources(component: RelationComponent) {
  const { id, sections, route } = component;
  const elements = {
    Experiment: '<Experiment model={model} design={design} />',
    Figures: '<Figures diagram={graphics.diagram} counts={graphics.counts} render={graphicView} />',
    Rule: '<Rule formula={graphics.rule}>{graphicView(graphics.rule)}</Rule>',
    Witnesses: '<Witnesses model={model} />',
  };
  const graphics = sections.includes('Figures') || sections.includes('Rule');
  return {
    [`app/model/${id}.ts`]: `import type { RelationComponent } from '@sdk/sdsl/idea';
import { evaluateRelation } from '@sdk/generator/component/relation';

export const design: RelationComponent = ${literal(component)};

export function relationStudy({ edge }: { edge?: string | string[] }) {
  return evaluateRelation(design, edge === design.candidate.join(''));
}

export type RelationStudy = ReturnType<typeof relationStudy>;
`,
    [`app/graphics/${id}.tsx`]: `import { ${sections.join(', ')} } from '@sdk/ui/study/relation';
${graphics ? "import { graphicView } from '@sdk/generator/template/graphic';\n" : ''}import { design, type RelationStudy } from '../model/${id}';

export function Study({ model }: { model: RelationStudy }) {
${graphics ? '  const { graphics } = model;\n' : ''}  return <main id={design.id} className="mx-auto max-w-5xl space-y-6 text-ink">
    <header>
      <h1 className="text-3xl font-semibold tracking-tight">{design.title}</h1>
      {design.description && <p className="mt-2 text-sm text-slate-600">{design.description}</p>}
    </header>
${sections.map(section => '    ' + elements[section]).join('\n')}
  </main>;
}
`,
    [`app/view/${id}.ts`]: `import { createElement } from 'react';
import type { RelationStudy } from '../model/${id}';
import { Study } from '../graphics/${id}';

export function View(model: RelationStudy) {
  return createElement(Study, { model });
}
`,
    [`app/controller/${id}.ts`]: `import { relationStudy } from '../model/${id}';
import { View } from '../view/${id}';

export function render(query: { edge?: string | string[] }) {
  return View(relationStudy(query));
}
`,
    [`app/(controller)${route}/page.ts`]: `import { render } from '@/controller/${id}';

export const metadata = { title: ${literal(component.title)} };

export default async function Page({ searchParams }: { searchParams: Promise<{ edge?: string | string[] }> }) {
  return render(await searchParams);
}
`,
  };
}
