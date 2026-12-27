import { resolve } from 'node:path';
import { pluginMethodId } from '@sdk/sdsl/plugin-api';
import { logicframe, logicframeOperations } from '../../logicframe';
import { dhatuSource, parseDhatu, runDhatu } from '../server/dhatu';
import { localHost } from '../server/monitor';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { frameTransport } from '../server/frame-port';
import type { StudioApi } from '../api.generated';
import { interpretSupplier, runSupplier } from '@/data/metaframe/supplier-questions';
import { languageStudies } from '@/data/baseframe';

const methods = Object.entries(logicframeOperations).map(([method, { source, description }]) => ({
  id: pluginMethodId(logicframe.id, method), source, description,
}));

const checkout = () => resolve(/* turbopackIgnore: true */ process.cwd(), '../../..');

function study(host: string | null) {
  if (localHost(host)) {
    try { return dhatuSource(checkout()); } catch { /* Keep the other studies available. */ }
  }
  return null;
}

export class LogicFrameModel {
  static async frameComponents(host: string | null) {
    const { CatalogModel } = await import('./catalog');
    const { componentEntries } = await import('@/data/logicframe/components');
    const catalog = await CatalogModel.load({ host, query: { group: 'components' } });
    return componentEntries(catalog.entries);
  }

  static parseDhatu(host: string | null, draft: unknown) {
    return parseDhatu(checkout(), host, draft);
  }

  static checkDhatu(host: string | null, draft: unknown) {
    return runDhatu(checkout(), host, draft);
  }

  static load({ host, query }: PluginRequest) {
    const studies = languageStudies(query);
    const workspaceExample = query.example === 'repeated' || query.example === 'boundary' ? query.example : 'terms';
    const mode = query.study === 'dhatu' || query.study === 'tokens' || query.study === 'suppliers'
      ? query.study : studies.showStudies ? 'studies' : 'workspace';
    return { ...studies, methods, mode, workspaceExample, grammarOpen: mode === 'dhatu' && query.mode === 'grammar', dhatu: study(host), transport: frameTransport() } as const;
  }

  static async askSupplier(api: StudioApi, question: string, execute: boolean) {
    const plan = await interpretSupplier(api, question);
    const evidence = execute === true ? await runSupplier(api, plan) : undefined;
    return { ok: true as const, plan, evidence };
  }
}

export type LogicFrameData = ReturnType<typeof LogicFrameModel.load>;
