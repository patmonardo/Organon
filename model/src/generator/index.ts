export { componentSources, generateApplication, installComponents } from './application/idea';
export type { Idea } from '../sdsl/idea';
export { scaffoldRecord } from './scaffold/record';
export type { RecordStore, Row } from './component/record-model';
export type { RecordActions } from './component/record-view';
export { graphicView } from './template/graphic';
export { buildWorkbench } from './scaffold/workbench';
export { generateRuntime } from './application/runtime';
export { runtimeSources } from './template/runtime';
