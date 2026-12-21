import { mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { dirname } from 'node:path';
import type { RecordStore, Row } from '../../src/generator';

// One local Next process. A missing file shows the example data until the
// first mutation. An empty saved collection stays empty on subsequent visits.
export function jsonStore(file: string, initial: Row[]): RecordStore {
  return {
    label: 'Local JSON',
    read() {
      try {
        return JSON.parse(readFileSync(file, 'utf8'));
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code === 'ENOENT') return initial;
        throw error;
      }
    },
    replace(rows) {
      mkdirSync(dirname(file), { recursive: true, mode: 0o700 });
      const candidate = file + '.' + crypto.randomUUID() + '.tmp';
      try {
        writeFileSync(candidate, JSON.stringify(rows, null, 2) + '\n', { flag: 'wx', mode: 0o600 });
        renameSync(candidate, file);
      } finally {
        rmSync(candidate, { force: true });
      }
    },
  };
}
