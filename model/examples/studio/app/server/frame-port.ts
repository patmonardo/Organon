import { runCli } from './cli';
import { GdsTsjsonResponseSchema, GdsFormOperations, kernelApplicationAddress, type KernelPort } from '@organon/logic';
import { directCollectionOp } from '@sdk/execution/direct-collect';
import { livePort, localHost } from './monitor';

// Local Studio can collect an inline Frame without a running Application Server.
// The executable is server configuration. Only the validated JSON goes to stdin.
const cli: KernelPort = {
  name: 'tsjson_cli', mode: 'live',
  async run(request) {
    const address = kernelApplicationAddress(request);
    const form = address?.facade === 'form_eval' ? address.op : undefined;
    const op = form === 'preview' || form === 'catalog'
      ? GdsFormOperations[form].parse(request.input).op : directCollectionOp(request);
    if (!op) throw new Error('Expected a Frame collection, Form catalog or Form preview request.');
    const result = GdsTsjsonResponseSchema.parse(await runCli(request.input));
    if (result.op !== op) throw new Error('Unexpected Kernel operation');
    return result.ok ? { ok: true, output: result.data } : { ok: false, error: result.error };
  },
};

export function framePort(host: string | null) {
  if (!localHost(host)) throw new Error('Open Studio on localhost to collect a Frame.');
  return process.env.ORGANON_APP_TOKEN ? livePort : cli;
}

export function frameTransport() {
  return process.env.ORGANON_APP_TOKEN ? 'Application Server' : 'tsjson_cli';
}
