import { GdsApplicationAddressSchema, GdsTsjsonResponseSchema, gdsApplicationOperationId, type KernelPort } from '@organon/logic';
import { z } from 'zod';

const request = GdsApplicationAddressSchema.partial({ facade: true }).loose();

// The server owns the scope. Browser input cannot choose a user or database.
export function applicationScope() {
  return {
    user: { username: process.env.ORGANON_WORKBENCH_USER || 'contact-demo' },
    databaseId: process.env.ORGANON_WORKBENCH_DATABASE || 'contact-demo',
  };
}

/** A local Application Server already running in a separate process. */
export function connectApplicationServer(signal?: AbortSignal): KernelPort {
  const token = process.env.ORGANON_APP_TOKEN;
  if (!token) throw new Error('Set ORGANON_APP_TOKEN to the local Application Server token.');
  const port = z.coerce.number().int().min(1).max(65535).parse(process.env.ORGANON_APP_PORT ?? 8080);
  const base = `http://127.0.0.1:${port}/v0.3`;
  return {
    name: 'applications-rest', mode: 'live',
    async run({ input, model }) {
      const { facade, op, ...params } = request.parse(input);
      if (facade && model.id !== gdsApplicationOperationId({ facade, op })) {
        throw new Error('Kernel model and operation disagree.');
      }
      if (!facade && Object.keys(params).length) {
        throw new Error('REST session observations accept no parameters.');
      }
      const path = (facade ? [facade, op] : [op]).map(encodeURIComponent).join('/');
      const response = await fetch(`${base}/${path}`, {
        method: facade ? 'POST' : 'GET',
        headers: { Authorization: 'Bearer ' + token, 'Content-Type': 'application/json' },
        body: facade ? JSON.stringify(params) : undefined,
        redirect: 'error', cache: 'no-store', signal,
      });
      const result = GdsTsjsonResponseSchema.parse(await response.json());
      if (result.ok && (facade === 'form_eval' || facade === 'collections' || facade === 'algorithms')
          && (!response.ok || result.op !== op)) {
        const name = { form_eval: 'Form', collections: 'Collections', algorithms: 'Algorithms' }[facade];
        throw new Error('Unexpected ' + name + ' response');
      }
      return result.ok ? { ok: true, output: result.data } : { ok: false, error: result.error };
    },
  };
}
