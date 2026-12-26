// The standard distribution links to the local SDK through the Application's @sdk alias.
// Keep these imports separate so a schema consumer never needs to load React or services.
const modules = {
  schema: {
    name: 'Schemas',
    description: 'Zod contracts for Models, Forms and display shapes',
    source: `export * from '@sdk/schema';
export { IdeaSchema, BusinessFormSchema } from '@sdk/sdsl/idea';
export { RecordSpecSchema, RecordFeatureSchema } from '@sdk/sdsl/record-model';
export { RecordPlanSchema } from '@sdk/sdsl/record-plan';`,
  },
  sdsl: {
    name: 'SDSL',
    description: 'Model declarations, Features, Plans and queries',
    source: `export type { Idea, BusinessForm, PluginRequest } from '@sdk/sdsl/idea';
export { recordDesign } from '@sdk/sdsl/record-design';
export { recordContext } from '@sdk/sdsl/record-context';
export { prepareRecord, recordValues, type RecordSpec, type RecordDeclaration } from '@sdk/sdsl/record-model';
export { resolveRecordList, requireRecordPlan, recordPlanAccess, type RecordPlan } from '@sdk/sdsl/record-plan';
export * from '@sdk/data/sdsl';`,
  },
  adapters: {
    name: 'React adapters',
    description: 'Render display documents, shapes, lists and tables',
    source: `export * from '@sdk/sdsl/react-adapter';
export * from '@sdk/sdsl/react-shape-adapter';
export { renderList } from '@sdk/graphics/list/render';
export { TableShapeAdapter } from '@sdk/graphics/table/table';`,
  },
  ui: {
    name: 'React components',
    description: 'Typography, controls, navigation, cards, Forms and tables',
    source: `export * from '@sdk/graphics/text/text';
export { ButtonRenderer } from '@sdk/graphics/button/button';
export { LinkRenderer } from '@sdk/graphics/button/link';
export { CardRenderer, StatCardRenderer, ContainerCardRenderer } from '@sdk/graphics/card/card';
export { NavLinksRenderer } from '@sdk/graphics/list/navlinks';
export { SideNavRenderer } from '@sdk/graphics/list/sidenav';
export { EmptyDashboard } from '@sdk/graphics/dashboard/empty';
export { BreadcrumbsRenderer } from '@sdk/graphics/list/breadcrumbs';
export { PaginationRenderer } from '@sdk/graphics/list/pagination';
export { SearchRenderer } from '@sdk/graphics/search/search';
export { ListRenderer } from '@sdk/graphics/list/list';
export { TableRenderer, Table } from '@sdk/graphics/table/table';
export { FormRenderer } from '@sdk/graphics/form/renderer';
export { FieldRenderer } from '@sdk/graphics/form/field';
export { RecordPage, type RecordActions } from '@sdk/graphics/record/page';
export { RecordForm, type RecordDraft } from '@sdk/graphics/form/record';`,
  },
  data: {
    name: 'Data services',
    description: 'Record Models, local JSON storage and in-memory services',
    source: `export * from '@sdk/data';
export { jsonStore } from '@sdk/data/json-store';
export { recordModel } from '@sdk/data/record-model';
export { RepositoryModel, RecordConflict, type RecordListRequest } from '@sdk/data/record-repository';`,
  },
  execution: {
    name: 'Execution',
    description: 'Record Controllers, SQL generation and result mapping',
    source: `export * from '@sdk/execution';
export { recordController, repositoryController, type RecordScreen } from '@sdk/execution/record-controller';`,
  },
};

// The inventory describes installed source. It does not start services or import the modules.
export function runtimeSources(): Record<string, string> {
  const files: Record<string, string> = {};
  const inventory = Object.entries(modules).map(([id, { name, description, source }]) => {
    const path = `app/runtime/${id}.ts`;
    files[path] = source + '\n';
    return { id, name, description, path };
  });
  files['app/runtime/index.ts'] = `export const runtimeModules = ${JSON.stringify(inventory, null, 2)} as const;\n`;
  return files;
}
