import { execFile } from 'node:child_process';
import { resolve } from 'node:path';

export function runCli(input: unknown): Promise<unknown> {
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
            : 'Unable to run tsjson_cli.'));
          return;
        }
        try { accept(JSON.parse(stdout)); } catch (cause) { reject(cause); }
      });
    child.stdin?.on('error', (error: NodeJS.ErrnoException) => { if (error.code !== 'EPIPE') reject(error); });
    child.stdin?.end(JSON.stringify(input));
  });
}
