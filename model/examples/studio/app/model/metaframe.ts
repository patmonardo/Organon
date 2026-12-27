import type { PluginRequest } from '@sdk/sdsl/idea';
import type { Operation } from '@/data/metaframe/maxima';
import { runMaxima } from '@/server/maxima';
import { functionExample } from '@/data/metaframe';
import { languageStudies } from '@/data/baseframe';
import { frameTransport } from '../server/frame-port';

export class MetaFrameModel {
  static load(request: PluginRequest) {
    const { studies, initial, showStudies } = languageStudies(request.query);
    const { study, example } = request.query;
    const workspaceExample = example === 'readings' || example === 'offers' ? example : 'terms';
    const mode = study === 'sml' || study === 'rsx' || study === 'relations' || study === 'sets' ? study : showStudies ? 'studies' : 'workspace';
    const exampleSource = study === 'rsx' && request.query.example === 'functions' ? functionExample() : undefined;
    const perspective = typeof request.query.perspective === 'string' ? request.query.perspective : undefined;
    return { initial, mode, workspaceExample, perspective, exampleSource, transport: frameTransport(), walks: studies.walks.rows, estimates: studies.surprisal.rows } as const;
  }

  static async frameComponents(host: string | null) {
    const { CatalogModel } = await import('./catalog');
    const { componentEntries } = await import('@/data/metaframe/components');
    const catalog = await CatalogModel.load({ host, query: { group: 'components' } });
    return componentEntries(catalog.entries);
  }

  static maxima(source: string, formula: string, op: Operation) {
    return runMaxima(source, formula, op);
  }
}

export type MetaFrameData = ReturnType<typeof MetaFrameModel.load>;
