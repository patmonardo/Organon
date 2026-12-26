import { storedRecords } from '../../data/record-model';
import { prismaRecordModel } from '../prisma';
import type { RecordComponent, RelationComponent, SpecializedPlugin } from '../../sdsl/idea';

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

// Studio binds through its installed Runtime. Preserve direct SDK imports for existing applications.
const runtimeImports = {
  model: `import type { BusinessForm } from '../runtime/sdsl';
import { jsonStore, recordModel } from '../runtime/data';`,
  view: `import { recordDesign } from '../runtime/sdsl';
import type { RecordScreen } from '../runtime/execution';
import { RecordPage, type RecordActions } from '../runtime/ui';`,
  controller: '../runtime/execution',
  draft: '@/runtime/ui',
  context: '@/runtime/sdsl',
};

const sdkImports = {
  model: `import type { BusinessForm } from '@sdk/sdsl/idea';
import { jsonStore } from '@sdk/generator/component/json-store';
import { recordModel } from '@sdk/generator/component/record-model';`,
  view: `import { recordDesign } from '@sdk/generator/template/record';
import type { RecordScreen } from '@sdk/generator/component/record-controller';
import { RecordPage, type RecordActions } from '@sdk/graphics/record/page';`,
  controller: '@sdk/generator/component/record-controller',
  draft: '@sdk/graphics/form/record',
  context: '@sdk/sdsl/record-context',
};

export function recordSources({ id, route, record, view, store, controller: named }: RecordComponent, runtime = false) {
  const imports = runtime ? runtimeImports : sdkImports;
  const base = 'app/(controller)' + route;
  const prisma = 'provider' in store;
  const controller = prisma ? 'repositoryController' : 'recordController';
  const form = literal({ route, record, view });
  const initial = storedRecords(record, store.initial);
  const model = prisma ? prismaRecordModel(record, form, runtime) : `import { homedir } from 'node:os';
import { join } from 'node:path';
${imports.model}

export type Row = {
  id: string;
${record.features.map(f => `  ${f.id}: string;`).join('\n')}
};

export const form = ${form} satisfies BusinessForm;

const root = process.env.XDG_DATA_HOME || join(homedir(), '.local', 'share');
const initial: Row[] = ${literal(initial)};
export const store = jsonStore(join(root, 'organon', '${store.directory}', '${id}.json'), initial);
export const model = recordModel(form.record, store);
`;
  if (named) return {
    [`app/model/${id}.ts`]: model,
    ...recordPages(id, base, named, record.title, imports, prisma),
  };
  return {
    [`app/model/${id}.ts`]: model,
    [`app/view/${id}.ts`]: `import { createElement } from 'react';
${imports.view}
import { form${prisma ? '' : ', store'} } from '../model/${id}';

export const design = recordDesign(form);

export function View({ page, handlers }: { page: RecordScreen; handlers: RecordActions }) {
  return createElement(RecordPage, { design, storeLabel: ${prisma ? "'PostgreSQL'" : 'store.label'}, page, handlers });
}
`,
    [`app/controller/${id}.ts`]: `import { ${controller} } from '${imports.controller}';
import { model } from '../model/${id}';
import { View } from '../view/${id}';

export const controller = ${controller}(model, View);
`,
    [base + '/[[...path]]/page.ts']: `import { notFound } from 'next/navigation';
${runtime ? '' : "import { application } from '@/components';\n"}import { controller } from '@/controller/${id}';
import { save, remove, cancel } from '../actions';

export const metadata = { title: ${literal(record.title)}${runtime ? '' : " + ' · ' + application.name"} };

export default async function Page({ params, searchParams }: {
  params: Promise<{ path?: string[] }>;
  searchParams: Promise<{ query?: string; page?: string }>;
}) {
  const { path } = await params;
  const { query, page } = await searchParams;
  return ${prisma ? 'await ' : ''}controller.render({ path, query, page }, { save, remove, cancel }) ?? notFound();
}
`,
    [base + '/actions.ts']: `'use server';

import { redirect } from 'next/navigation';
import { revalidatePath } from 'next/cache';
import type { RecordDraft } from '${imports.draft}';
import { controller } from '@/controller/${id}';
import { form } from '@/model/${id}';

export async function save(id: string | null, _draft: RecordDraft, data: FormData) {
  const result = ${prisma ? 'await ' : ''}controller.save(id, data);
  if (!result.ok) return result.draft;
  revalidatePath(form.route, 'layout');
  redirect(form.route + '/' + result.id);
}

export async function remove(id: string) {
  ${prisma ? 'await ' : ''}controller.remove(id);
  revalidatePath(form.route, 'layout');
  redirect(form.route);
}

export async function cancel() {
  redirect(form.route);
}
`,
    [base + '/context/route.ts']: `import { recordContext } from '${imports.context}';
import { application } from '@/components';
import { form } from '@/model/${id}';
import { design } from '@/view/${id}';

export function GET() {
  return Response.json({ application, component: design, context: recordContext(form.record) });
}
`,
  };
}

// Next adapts route parameters and form submissions. The Application Controller
// decides which records, actions and Views are available.
function recordPages(
  id: string, base: string, controller: string, title: string,
  imports: typeof sdkImports, prisma: boolean,
) {
  const view = controller.replace(/Controller$/, 'View');
  const binding = `import { ${controller} } from '@/controller/${id}';`;
  const page = `${binding}

export const metadata = { title: ${literal(title)} };
`;
  const detail = (method: string) => `${page}
export default async function Page({ params }: { params: Promise<{ id: string }> }) {
  return ${controller}.${method}((await params).id);
}
`;
  return {
    [`app/view/${id}.ts`]: `import { createElement } from 'react';
${imports.view}
import { form${prisma ? '' : ', store'} } from '../model/${id}';

export class ${view} {
  static readonly design = recordDesign(form);

  constructor(private readonly page: RecordScreen) {}

  display(handlers: RecordActions) {
    return createElement(RecordPage, {
      design: ${view}.design, storeLabel: ${prisma ? "'PostgreSQL'" : 'store.label'}, page: this.page, handlers,
    });
  }
}
`,
    [base + '/page.ts']: `${page}
export default async function Page({ searchParams }: {
  searchParams: Promise<{ query?: string | string[]; page?: string | string[] }>;
}) {
  const { query, page } = await searchParams;
  return ${controller}.list(Array.isArray(query) ? query[0] : query, Array.isArray(page) ? page[0] : page);
}
`,
    [base + '/create/page.ts']: `${page}
export default function Page() {
  return ${controller}.createForm();
}
`,
    [base + '/[id]/page.ts']: detail('details'),
    [base + '/[id]/edit/page.ts']: detail('editForm'),
    [base + '/[id]/delete/page.ts']: detail('deleteForm'),
    [base + '/actions.ts']: `'use server';

import type { RecordDraft } from '${imports.draft}';
${binding}

export async function save(id: string | null, _draft: RecordDraft, data: FormData) {
  return ${controller}.save(id, data);
}

export async function remove(id: string) {
  return ${controller}.remove(id);
}

export async function cancel() {
  return ${controller}.cancel();
}
`,
    [base + '/context/route.ts']: `${binding}

export function GET() {
  return ${controller}.context();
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
    [`app/graphics/${id}.tsx`]: `import { ${sections.join(', ')} } from '@sdk/graphics/study/relation';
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

// The host stays on the server. Only the Model result and public route go to React.
export function pluginPage(id: string, title: string, controller?: string, method = 'display', runtime = false) {
  return `import { headers } from 'next/headers';
import type { PluginRequest } from '${runtime ? '@/runtime/sdsl' : '@sdk/sdsl/idea'}';
import { ${controller ?? 'render'} } from '@/controller/${id}';

export const metadata = { title: ${literal(title)} };

export default async function Page({ searchParams }: { searchParams: Promise<PluginRequest['query']> }) {
  const host = (await headers()).get('host');
  return ${controller ? controller + '.' + method : 'render'}({ host, query: await searchParams });
}
`;
}

export function specializedSources({ id, route, name, title, controller }: SpecializedPlugin) {
  const page = pluginPage(id, title ?? name, controller);
  if (controller) {
    const view = controller.replace(/Controller$/, 'View');
    return {
      [`app/(controller)${route}/page.ts`]: page,
      [`app/view/${id}.ts`]: `import { createElement, type ComponentProps } from 'react';
import Component from '@/graphics/${id}';

export class ${view} {
  constructor(private readonly model: ComponentProps<typeof Component>['model']) {}

  display() {
    return createElement(Component, { model: this.model, route: ${literal(route)} });
  }
}
`,
    };
  }
  return {
    [`app/view/${id}.ts`]: `import { createElement } from 'react';
import Component from '@/graphics/${id}';
import type { load } from '@/model/${id}';

export function View(model: Awaited<ReturnType<typeof load>>) {
  return createElement(Component, { model, route: ${literal(route)} });
}
`,
    [`app/controller/${id}.ts`]: `import type { PluginRequest } from '@sdk/sdsl/idea';
import { load } from '@/model/${id}';
import { View } from '@/view/${id}';

export async function render(request: PluginRequest) {
  return View(await load(request));
}
`,
    [`app/(controller)${route}/page.ts`]: page,
  };
}
