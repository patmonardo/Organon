import * as React from 'react';
import { createServer } from 'node:http';
import { readFileSync } from 'node:fs';
import { renderToStaticMarkup } from 'react-dom/server';
import { datasetFolder, openRustDirectory } from './rust-directory.js';
import { typeSystemView } from './view.js';

const stylesheet = new URL('./style.css', import.meta.url);

export function serveDirectory(port: number, label = 'Organon Directory') {
  const origin = 'http://127.0.0.1:' + port;
  return createServer((req, res) => {
    res.setHeader('Cache-Control', 'no-store');
    res.setHeader('Content-Security-Policy', "default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; frame-ancestors 'none'");
    if (!['127.0.0.1:' + port, 'localhost:' + port].includes(req.headers.host ?? '')) return res.writeHead(403).end();
    if (req.method !== 'GET') return res.writeHead(405, { Allow: 'GET' }).end();
    const url = new URL(origin + (req.url ?? '/'));
    function send(body: React.ReactNode, status: number, navigation?: React.ReactNode) {
      const page = <html lang="en">
        <head>
          <title>{'Type System · ' + label}</title>
          <meta name="viewport" content="width=device-width, initial-scale=1" />
          <style>{readFileSync(stylesheet, 'utf8')}</style>
        </head>
        <body>
          <header><a href="/">Type System</a><span>{label}</span></header>
          <main>
            {navigation}
            <section className="content">{body}</section>
          </main>
          <footer>Read only · {datasetFolder}/.frame</footer>
        </body>
      </html>;
      res.writeHead(status, { 'Content-Type': 'text/html; charset=utf-8' });
      res.end('<!doctype html>' + renderToStaticMarkup(page));
    }
    try {
      const directory = openRustDirectory();
      const { body, status, navigation } = typeSystemView(directory, url);
      send(body, status, navigation);
    } catch (cause) {
      console.error(cause);
      return send(<p role="alert">Could not read {url.pathname} from the saved Directory.</p>, 503);
    }
  }).listen(port, '127.0.0.1', () => console.log(label + ' · ' + origin));
}

if (import.meta.main) serveDirectory(Number(process.env.TYPE_SYSTEM_PORT ?? 3387));
