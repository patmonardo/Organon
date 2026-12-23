import { headers } from 'next/headers';
import { localHost } from '../model/monitor';
import { workspace } from '../model/source';
import { codeMap, type MapQuery } from '../model/runtime';
import { runtimeModules } from '../runtime';
import { RuntimeView } from '../view/runtime';

export class RuntimeController {
  static modules() {
    return RuntimeView.modules(runtimeModules);
  }

  private static async checkout() {
    const local = localHost((await headers()).get('host'));
    const repo = local ? await workspace().catch(() => null) : null;
    return { local, repo };
  }

  static async codeMap(query: MapQuery) {
    const { repo } = await this.checkout();
    return RuntimeView.codeMap(await codeMap(query, repo));
  }

  static async source({ file, bookmarks }: { file?: string; bookmarks?: string }) {
    const { local, repo } = await this.checkout();
    const saved = bookmarks === '1';
    const path = !saved && typeof file === 'string' ? file : '';
    const source = repo && path ? await repo.read(path) : null;
    return RuntimeView.source({ paths: repo?.paths, file: path, source, saved, local });
  }
}
