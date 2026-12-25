import { execFile } from 'node:child_process';
import { resolve } from 'node:path';
import { matchesRecording } from '../data/pinakes/bibframe';

// Keep the million-Link graph on the host. The browser cannot specify a program,
// an executable or a file. Concurrent checks share a single native collection.
let pending: Promise<boolean> | undefined;
export function verifyHubs() {
  if (pending) return pending;
  const binary = resolve(/* turbopackIgnore: true */ process.cwd(), '../../../target/debug/examples/dataset_bf_rdf');
  pending = new Promise<boolean>((accept, reject) => {
    execFile(/* turbopackIgnore: true */ binary, ['--studio'], { timeout: 90000, maxBuffer: 32 * 1024 * 1024, encoding: 'utf8' },
      (error, stdout) => {
        if (error) return reject(new Error(error.code === 'ENOENT'
          ? 'Build the example with cargo build --locked -p gds --example dataset_bf_rdf.'
          : 'The BIBFRAME example failed. Check the Parquet fixtures and rebuild dataset_bf_rdf.'));
        try {
          accept(matchesRecording(JSON.parse(stdout)));
        } catch {
          reject(new Error('Unexpected Kernel reply. Rebuild the dataset_bf_rdf example.'));
        }
      });
  }).finally(() => { pending = undefined; });
  return pending;
}
