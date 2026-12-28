import * as React from 'react';
import { createServer } from 'node:http';
import { readFileSync } from 'node:fs';
import { renderToStaticMarkup } from 'react-dom/server';
import { componentView, datasetFolder, openRustDirectory } from './rust-directory';
import { Directory, Table } from './rust-schemas';
import { Type } from './models';

const port = Number(process.env.TYPE_SYSTEM_PORT ?? 3387);
const origin = 'http://127.0.0.1:' + port;
const css = readFileSync(new URL('./style.css', import.meta.url), 'utf8');
let reader: ReturnType<typeof openRustDirectory> | undefined;

createServer((req, res) => {
  res.setHeader('Cache-Control', 'no-store');
  res.setHeader('Content-Security-Policy', "default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; frame-ancestors 'none'");
  if (!['127.0.0.1:' + port, 'localhost:' + port].includes(req.headers.host ?? '')) return res.writeHead(403).end();
  if (req.method !== 'GET') return res.writeHead(405, { Allow: 'GET' }).end();
  const { pathname, searchParams } = new URL(origin + (req.url ?? '/'));
  let path = ['/', '/schemas'].includes(pathname) ? '/schemas/Schema' : pathname;
  function send(body: React.ReactNode, status = 200) {
    const page = <html lang="en">
      <head>
        <title>Type System · Organon Directory</title>
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <style>{css}</style>
      </head>
      <body>
        <header><a href="/">Type System</a><span>Organon Directory</span></header>
        <main>
          {reader && <Directory schemas={reader.schemas} path={path} />}
          <section className="content">{body}</section>
        </main>
        <footer>Read only · {datasetFolder}/.frame</footer>
      </body>
    </html>;
    res.writeHead(status, { 'Content-Type': 'text/html; charset=utf-8' });
    res.end('<!doctype html>' + renderToStaticMarkup(page));
  }
  try {
    const directory = reader ??= openRustDirectory();
    const allModels = path === '/models' || path.startsWith('/models/tables/');
    if (allModels) {
      const table = path === '/models' ? 'model' : path.slice('/models/tables/'.length);
      path = '/schemas/MetaFrame/model/' + table;
    }
    const missing = () => send(<p>This entry is absent from the Directory.</p>, 404);
    const view = componentView.safeParse(searchParams.get('view') ?? (allModels ? 'data' : 'schema'));
    const offset = searchParams.get('offset') ?? '0';
    if (!view.success || !/^\d{1,10}$/.test(offset) || Number(offset) > 0xffffffff ||
        (view.data !== 'schema' && path.split('/').length !== 5)) {
      return send(<p>Invalid view or row offset.</p>, 400);
    }
    const entry = directory.inspect(path, view.data);
    if (!entry) return missing();
    if (path.split('/').length === 3) {
      const mark = searchParams.get('mark') ?? undefined;
      if (mark && mark.length > 128) return send(<p>Use at most 128 characters.</p>, 400);
      const reading = entry.selected.form === 'object' ? directory.model(path, mark) : undefined;
      return send(<Type entry={entry} reading={reading} />);
    }
    const result = view.data === 'schema' ? undefined : directory.component(path, view.data, Number(offset));
    return send(<Table {...entry} view={view.data} result={result} />);
  } catch (cause) {
    console.error(cause);
    return send(<p role="alert">Could not read {path} from the saved Directory.</p>, 503);
  }
}).listen(port, '127.0.0.1', () => console.log('Type System · ' + origin));
