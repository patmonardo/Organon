import type { PluginRequest } from '@sdk/sdsl/idea';
import { frameTransport } from '../server/frame-port';
import type { StudioApi } from '../api.generated';
import { interpretSupplier, runSupplier } from '@/data/metaframe/supplier-questions';
import { languageStudies } from '@/data/baseframe';

export class LogicFrameModel {
  static load({ query }: PluginRequest) {
    const studies = languageStudies(query);
    const mode = query.study === 'tokens' || query.study === 'suppliers'
      ? query.study : studies.showStudies ? 'studies' : 'workspace';
    return { ...studies, mode, transport: frameTransport() } as const;
  }

  static async askSupplier(api: StudioApi, question: string, execute: boolean) {
    const plan = await interpretSupplier(api, question);
    const evidence = execute === true ? await runSupplier(api, plan) : undefined;
    return { ok: true as const, plan, evidence };
  }
}

export type LogicFrameData = ReturnType<typeof LogicFrameModel.load>;
