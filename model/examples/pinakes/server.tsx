import * as React from 'react';
import { createServer } from 'node:http';
import { readFileSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { renderToStaticMarkup } from 'react-dom/server';
import { z } from 'zod';
import { ApplicationHost } from '../../src/execution/application-host';
import { cliFramePort, runKernelCli } from '../../src/execution/kernel-cli';
import { createAgentApi } from '../../src/sdsl/agent.generated';
import { DirectoryList } from '../../src/graphics/list/directory';
import { Corpus } from './corpus';
import { collectDirectory, type Collection } from './collect';
import { identity, keyLimit, lookup, pinakes } from './index';
import { directoryFromApplications } from './entries';

// Only the operator can supply additional trusted generated modules, at startup.
const inputs = await Promise.all(process.argv.slice(2).map(async file =>
  (await import(pathToFileURL(file).href)).application));
const operations = {
  resolve: { name: 'Resolve a name', run: resolve },
  collect: { name: 'Collect Directory', run: collect },
};
const methods = Object.entries(operations).map(([id, { name }]) => ({ id, name }));
const directory = directoryFromApplications([{ ...identity, components: [], methods }, ...inputs]);
const app = new ApplicationHost().register(pinakes(() => directory));
const binary = process.env.ORGANON_TSJSON_CLI || fileURLToPath(new URL('../../../target/debug/tsjson_cli', import.meta.url));
const { collections } = createAgentApi(cliFramePort(input => runKernelCli(binary, input)));
const scope = { user: { username: identity.id }, databaseId: 'inline' };
const css = readFileSync(new URL('./style.css', import.meta.url), 'utf8');
const port = z.coerce.number().int().min(1).max(65535).parse(process.env.PINAKES_PORT ?? 3387);
const origin = 'http://127.0.0.1:' + port;
const kinds = ['Application', 'Plugin', 'Component', 'Method'];
const items = directory.nodes.map(node => ({
  name: node.name, path: node.id, kind: node.label,
  href: '/?' + new URLSearchParams({ key: node.key, label: node.label }),
}));

function resolve(query: z.output<typeof lookup>) {
  return app.run(operations.resolve.name, api => api.resolve(collections, scope, query));
}
function collect() {
  return app.run(operations.collect.name, api => collectDirectory(collections, scope, api.directory));
}
type Result = Awaited<ReturnType<typeof resolve>>;

function Reading({ result }: { result: Result }) {
  const { candidates, matches, selection } = result;
  return <section aria-label="Lookup result">
    <h3>{matches.length ? 'Resolved paths' : 'No matching path'}</h3>
    {matches.map(row => <p key={row.path} className="path"><code>{row.path}</code></p>)}
    <details open>
      <summary>BaseFrame · {candidates.length} {candidates.length === 1 ? 'candidate' : 'candidates'}</summary>
      <pre>{result.gql}</pre>
      {candidates.map(row => <p key={row.path}>{row.kind} <code>{row.path}</code></p>)}
    </details>
    {selection ? <details>
      <summary>MetaFrame · {matches.length} of {candidates.length} selected</summary>
      <pre>{selection.script}</pre>
    </details> : <p>No candidates. MetaFrame was not called.</p>}
    <p className="source">Kernel · {result.source.port} · {scope.user.username} / {scope.databaseId}</p>
  </section>;
}

function Resolver({ query, result, error }: { query: z.input<typeof lookup>; result?: Result; error?: string }) {
  return <>
    <p>Choose a declared name or look it up by key and kind.</p>
    <div className="columns">
      <section>
        <h2>Declarations</h2>
        <p>Names loaded when Pinakes started.</p>
        <DirectoryList items={items} selected={result?.matches.length === 1 ? result.matches[0].path : undefined} />
      </section>
      <section>
        <h2>Resolve a name</h2>
        <form method="get" action="/">
          <label>Key<input name="key" defaultValue={query.key} required maxLength={keyLimit} autoComplete="off" /></label>
          <label>Kind<select name="label" defaultValue={query.label}>
            {kinds.map(kind => <option key={kind}>{kind}</option>)}
          </select></label>
          <button>Resolve</button>
        </form>
        {error ? <p role="alert">{error}</p> : result ? <Reading result={result} /> :
          <p>BaseFrame finds the key. MetaFrame selects the kind.</p>}
      </section>
    </div>
  </>;
}

function Page({ query, result, error, word, data }: {
  query: z.input<typeof lookup>; result?: Result; error?: string; word?: string; data?: Collection;
}) {
  return <html lang="en">
    <head>
      <title>Pinakes · Directory</title>
      <meta name="viewport" content="width=device-width, initial-scale=1" />
      <style>{css}</style>
    </head>
    <body>
      <header><div><a href="/">Pinakes</a><span>Organon</span></div></header>
      <main>
        <div className="heading">
          <h1>Directory</h1>
          {word === undefined ? <a href="/collect">Collect Directory →</a> : <a href="/">← Resolve a name</a>}
        </div>
        {word === undefined ? <Resolver query={query} result={result} error={error} /> :
          data ? <Corpus data={data} word={word} /> : <p role="alert">{error}</p>}
      </main>
    </body>
  </html>;
}

createServer(async (req, res) => {
  res.setHeader('Cache-Control', 'no-store');
  res.setHeader('Content-Security-Policy', "default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; frame-ancestors 'none'");
  if (req.method !== 'GET') return res.writeHead(405, { Allow: 'GET' }).end();
  if (req.headers.host !== '127.0.0.1:' + port && req.headers.host !== 'localhost:' + port) return res.writeHead(403).end();
  if (!req.url?.startsWith('/')) return res.writeHead(400).end();
  const url = new URL(origin + req.url);
  if (url.pathname !== '/' && url.pathname !== '/collect') return res.writeHead(404).end();
  const query = { key: url.searchParams.get('key') ?? (url.search ? '' : identity.id), label: url.searchParams.get('label') ?? 'Application' };
  let result: Result | undefined;
  let error: string | undefined;
  let data: Collection | undefined;
  const word = url.pathname === '/collect' ? (url.searchParams.get('word') ?? '').trim() : undefined;
  if (word !== undefined) {
    try {
      data = await operations.collect.run();
    } catch (cause) {
      res.statusCode = 502;
      console.error(cause);
      error = 'Directory collection failed. Check the Pinakes server log and retry.';
    }
  } else if (url.search) {
    const parsed = lookup.safeParse(query);
    if (!parsed.success || !kinds.includes(query.label)) {
      res.statusCode = 400;
      error = 'Enter a key and choose an available kind.';
    } else {
      try { result = await operations.resolve.run(parsed.data); }
      catch (cause) {
        res.statusCode = 502;
        console.error(cause);
        error = 'The Kernel lookup failed. Check tsjson_cli and the Pinakes server log, then retry.';
      }
    }
  }
  res.setHeader('Content-Type', 'text/html; charset=utf-8');
  res.end('<!doctype html>' + renderToStaticMarkup(<Page query={query} result={result} error={error} word={word} data={data} />));
}).listen(port, '127.0.0.1', () => console.log('Pinakes Directory · ' + origin));
