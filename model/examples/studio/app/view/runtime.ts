import { createElement } from 'react';
import type { CodeMapModel, SourceModel } from '../model/runtime';
import type { runtimeModules } from '../runtime';
import { Modules } from '../graphics/runtime/modules';
import { CodeMap } from '../graphics/runtime/map';
import { Source } from '../graphics/runtime/source';

export class RuntimeView {
  static modules(runtime: typeof runtimeModules) {
    return createElement(Modules, { runtime });
  }

  static codeMap(data: CodeMapModel) {
    return createElement(CodeMap, { data });
  }

  static source(data: SourceModel) {
    return createElement(Source, data);
  }
}
