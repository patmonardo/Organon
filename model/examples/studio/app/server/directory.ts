import { execFile } from 'node:child_process';
import { mkdir, mkdtemp } from 'node:fs/promises';
import { resolve } from 'node:path';
import { applications } from './applications';
import { verifyDataset, type StudioDataset, type DirectoryDataset } from '../data/directory/dataset';

let pending: Promise<DirectoryDataset> | undefined;

// The server supplies both the declarations and the executable. Only the local
// CLI requests a saved stage. The browser verifies the resident Directory.
export function loadDirectory() {
  return pending ??= applications.directory.run('Verify Directory', ({ directory }) => collect(directory))
    .finally(() => { pending = undefined; });
}

// Each save writes an independent snapshot of the resident declarations.
export async function saveDirectory() {
  const root = resolve(/* turbopackIgnore: true */ process.cwd(), '../../../target/pinakes');
  await mkdir(/* turbopackIgnore: true */ root, { recursive: true });
  const path = await mkdtemp(/* turbopackIgnore: true */ root + '/studio-');
  const result = await applications.directory.run('Save Directory', ({ directory }) => collect(directory, path));
  return { ...result, path };
}

function collect(graph: StudioDataset, path?: string) {
  const binary = resolve(/* turbopackIgnore: true */ process.cwd(), '../../../target/debug/examples/dataset_pinakes');
  const args = path ? [path] : [];
  return new Promise<DirectoryDataset>((accept, reject) => {
    const child = execFile(/* turbopackIgnore: true */ binary, args,
      { encoding: 'utf8', timeout: 30000, maxBuffer: 8 * 1024 * 1024 }, (error, stdout, stderr) => {
        if (error) return reject(new Error(error.code === 'ENOENT'
          ? 'The optional Directory verifier is archived and its binary is missing. Name lookup is still available.'
          : 'Directory collection failed. ' + stderr.slice(-400)));
        try { accept(verifyDataset(graph, JSON.parse(stdout))); } catch (cause) { reject(cause); }
      });
    child.stdin?.on('error', (error: NodeJS.ErrnoException) => { if (error.code !== 'EPIPE') reject(error); });
    child.stdin?.end(JSON.stringify(graph));
  });
}
