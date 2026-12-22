import { execFile } from 'node:child_process';
import { resolve } from 'node:path';
import { GdsTsjsonResponseSchema, type KernelPort } from '@organon/logic';
import { livePort, localHost } from './monitor';

// Local Studio can collect an inline Frame without a running Application Server.
// The executable is server configuration. Only the validated JSON goes to stdin.
const cli: KernelPort = {
  name: 'tsjson_cli', mode: 'live',
  run({ input, model }) {
    const op = model.id === 'gds.collections.dataframeCollect' ? 'dataframeCollect'
      : model.id === 'gds.collections.baseframeCollect' ? 'baseframeCollect'
      : model.id === 'gds.collections.metaframeCollect' ? 'metaframeCollect' : undefined;
    if (!op) throw new Error('Expected a Frame collection request.');
    // The host supplies the Rust executable at runtime. Exclude both path resolution
    // and process launch so Next traces neither the debug binary nor the workspace.
    const binary = process.env.ORGANON_TSJSON_CLI
      || resolve(/* turbopackIgnore: true */ process.cwd(), '../../../target/debug/tsjson_cli');
    return new Promise((accept, reject) => {
      const child = execFile(/* turbopackIgnore: true */ binary, [], { timeout: 15000, maxBuffer: 12 * 1024 * 1024, encoding: 'utf8' },
        (error, stdout) => {
          if (error) {
            reject(new Error(error.code === 'ENOENT'
              ? 'Build the Kernel with cargo build -p gds --bin tsjson_cli or set ORGANON_TSJSON_CLI.'
              : 'Unable to collect the Frame with tsjson_cli.'));
            return;
          }
          try {
            const result = GdsTsjsonResponseSchema.parse(JSON.parse(stdout));
            if (result.ok && result.op !== op) throw new Error('Unexpected Kernel operation');
            accept(result.ok ? { ok: true, output: result.data } : { ok: false, error: result.error });
          } catch (cause) { reject(cause); }
        });
      child.stdin?.on('error', (error: NodeJS.ErrnoException) => { if (error.code !== 'EPIPE') reject(error); });
      child.stdin?.end(JSON.stringify(input));
    });
  },
};

export function framePort(host: string | null) {
  if (!localHost(host)) throw new Error('Open Studio on localhost to collect a Frame.');
  return process.env.ORGANON_APP_TOKEN ? livePort : cli;
}
