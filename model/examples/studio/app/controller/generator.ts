import { cookies, headers } from 'next/headers';
import { z } from 'zod';
import { inspectorReads } from '../api.generated';
import { activeMonitor, localHost, sessionCookie } from '@/model/monitor';
import { studioApi } from '@/model/plugin-api';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { load } from '@/model/generator';
import { GeneratorView } from '@/view/generator';
import { inspect } from '@/(controller)/generator/actions';

export type GeneratorModel = Awaited<ReturnType<typeof load>> & {
  inspect: typeof inspect;
};

export class GeneratorController {
  static async display(request: PluginRequest) {
    const view = new GeneratorView({ ...await load(request), inspect });
    return view.display();
  }

  static async inspect(operation: string, text: string, execute: boolean) {
    const host = (await headers()).get('host');
    if (!localHost(host)) throw new Error('Open Studio locally.');
    if (typeof text !== 'string' || text.length > 100_000) throw new Error('Expected a TSJSON example.');
    const monitor = activeMonitor((await cookies()).get(sessionCookie)?.value);
    const api = studioApi({ host, monitor });
    const payload = z.json().parse(JSON.parse(text));
    const result = await api.generator.validate({ operation, payload });
    if (!result.valid) return { error: result.issues.map(i => (i.path || 'request') + ' · ' + i.message).join('\n') };
    if (!execute) return { value: JSON.stringify(result.value, null, 2) };
    const read = inspectorReads(api).get(operation);
    if (!read) return { error: 'This operation is available for validation only.' };
    try {
      return { value: JSON.stringify(await read(payload), null, 2) };
    } catch (error) {
      return { error: error instanceof Error ? error.message : 'Model read failed.' };
    }
  }

}
