import { execFile } from 'node:child_process';
import { checkMaxima, prepareMaxima, type Operation } from '../data/metaframe/maxima';

let running = 0;

// Only the compiled arithmetic enters Maxima. Lisp is fixed and only prints
// the result tree. Use a fresh process so assumptions do not cross requests.
function evaluate(command: string): Promise<string> {
  return new Promise((resolve, reject) => {
    const child = execFile('maxima', ['--very-quiet', '--no-init'],
      { timeout: 8000, killSignal: 'SIGKILL', maxBuffer: 64 * 1024 }, (error, stdout) => {
        if (!error) return resolve(stdout);
        reject(new Error(error.code === 'ENOENT' ? 'Maxima is unavailable on the Studio server.'
          : error.killed ? 'Maxima exceeded its execution limit.' : 'The local Maxima process failed.'));
      });
    child.stdin?.on('error', () => reject(new Error('Could not send the expression to Maxima.')));
    child.stdin?.end([
      'smlresult:' + command + '$',
      'smltext:string(smlresult)$',
      ':lisp (let ((*print-pretty* nil)) (format t "TREE ~S~%TEXT ~A~%" $smlresult $smltext))',
      'quit();', '',
    ].join('\n'));
  });
}

export async function runMaxima(source: string, formula: string, op: Operation) {
  if (running >= 2) return { error: 'Maxima is busy. Try again in a moment.' };
  running++;
  try {
    const request = prepareMaxima(source, formula, op);
    const output = await evaluate(request.command);
    const result = /^TREE (.+)\r?\nTEXT (.+)$/m.exec(output);
    if (!result) throw new Error('Maxima did not return a readable result.');
    const [, tree, text] = result;
    return { tree, text, ...checkMaxima(request, tree) };
  } catch (error) {
    return { error: error instanceof Error ? error.message : 'Maxima could not complete the calculation.' };
  } finally {
    running--;
  }
}
