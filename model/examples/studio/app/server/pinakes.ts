import { execFile } from 'node:child_process';
import { mkdir, mkdtemp } from 'node:fs/promises';
import { resolve } from 'node:path';
import { studioDataset, verifyDataset, type PinakesDataset } from '../data/pinakes/dataset';

let pending: Promise<PinakesDataset> | undefined;

// The server supplies both the declarations and the executable. Only the local
// CLI requests a saved stage. Browser navigation is a read of the current build.
export function loadPinakes() {
  return pending ??= collect().finally(() => { pending = undefined; });
}

// Separate collections begin with separate declarations. They are independent
// snapshots, not successive stages of a Plan with a common history.
export async function savePinakes() {
  const root = resolve(/* turbopackIgnore: true */ process.cwd(), '../../../target/pinakes');
  await mkdir(/* turbopackIgnore: true */ root, { recursive: true });
  const path = await mkdtemp(/* turbopackIgnore: true */ root + '/studio-');
  return { ...await collect(path), path };
}

function collect(path?: string) {
  const graph = studioDataset();
  const binary = resolve(/* turbopackIgnore: true */ process.cwd(), '../../../target/debug/examples/dataset_pinakes');
  const args = path ? [path] : [];
  return new Promise<PinakesDataset>((accept, reject) => {
    const child = execFile(/* turbopackIgnore: true */ binary, args,
      { encoding: 'utf8', timeout: 30000, maxBuffer: 8 * 1024 * 1024 }, (error, stdout, stderr) => {
        if (error) return reject(new Error(error.code === 'ENOENT'
          ? 'Build the Kernel study with cargo build --locked -p gds --example dataset_pinakes.'
          : 'Directory collection failed. ' + stderr.slice(-400)));
        try { accept(verifyDataset(graph, JSON.parse(stdout))); } catch (cause) { reject(cause); }
      });
    child.stdin?.on('error', (error: NodeJS.ErrnoException) => { if (error.code !== 'EPIPE') reject(error); });
    child.stdin?.end(JSON.stringify(graph));
  });
}
