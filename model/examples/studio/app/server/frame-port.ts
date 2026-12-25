import { runCli } from './cli';
import { GdsCollectionsOperations, GdsLanguageOperations, GdsCorpusOperations, GdsTsjsonResponseSchema, type KernelPort } from '@organon/logic';
import { livePort, localHost } from './monitor';

const operations = new Map(Object.values({ ...GdsCollectionsOperations, ...GdsLanguageOperations, ...GdsCorpusOperations }).map(({ call }) => {
  const op = call.shape.op.value;
  return ['gds.collections.' + op, op] as const;
}));

// Local Studio can collect an inline Frame without a running Application Server.
// The executable is server configuration. Only the validated JSON goes to stdin.
const cli: KernelPort = {
  name: 'tsjson_cli', mode: 'live',
  async run({ input, model }) {
    const op = operations.get(model.id);
    if (!op) throw new Error('Expected a Frame collection request.');
    const result = GdsTsjsonResponseSchema.parse(await runCli(input));
    if (result.ok && result.op !== op) throw new Error('Unexpected Kernel operation');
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
