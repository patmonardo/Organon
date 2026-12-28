import { execFile } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dataset, example, exemplar, fixture, results, types } from './library.js';

const workbench = fileURLToPath(new URL('workbench.sh', import.meta.url));

type Run = { started: string; status: 'Running' | 'Passed' | 'Failed'; output: string };
let latest: Run | undefined;

// The browser never supplies a program, arguments or a filesystem path.
export function runDirectory() {
  if (latest?.status === 'Running') return;
  const started = new Date().toISOString();
  latest = { started, status: 'Running', output: '' };
  execFile('bash', [workbench, 'oculus', dataset], { timeout: 900_000 }, (error, stdout, stderr) => {
    latest = {
      started, status: error ? 'Failed' : 'Passed',
      output: [stdout, stderr || error?.message].filter(Boolean).join('\n'),
    };
  });
}

export function Study({ path }: { path: string }) {
  const running = latest?.status === 'Running';
  return <>
    <nav className="study" aria-label="Directory study">
      {[[exemplar, 'Study'], [example, 'Example'], [fixture, 'Fixture'], [results, 'Results'], [types, 'Type System']].map(([href, text]) =>
        <a key={href} href={href} aria-current={path === href ? 'page' : undefined}>{text}</a>)}
      <form method="post" action={results}>
        <button disabled={running}>{running ? 'Running…' : 'Run example'}</button>
      </form>
    </nav>
    {path === results && <>
      {running && <meta httpEquiv="refresh" content="2" />}
      <h1>Directory results</h1>
      <p><code>dataset_directory.rs</code> on <a href={fixture}>the Directory fixture</a></p>
      {!latest ? <p>No run yet in this server session.</p> : <>
        <p><strong>{latest.status}</strong> · Started <time>{latest.started}</time></p>
        {running ? <p>Cargo is building and running the example. This page refreshes automatically.</p>
          : <pre>{latest.output}</pre>}
      </>}
    </>}
  </>;
}
