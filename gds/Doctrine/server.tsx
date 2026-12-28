import { createServer } from 'node:http';
import { existsSync, readFileSync } from 'node:fs';
import { renderToStaticMarkup } from 'react-dom/server';
import {
  category, dataset, documents, example, exemplar, fixture, guide, index,
  listings, readDocument, results, typeRoute, types,
} from './library.js';
import { Directory, Library } from './directory.js';
import { Reader } from './reader.js';
import { runDirectory, Study } from './study.js';
import { addonPath, openRustDirectory } from '@organon/directory/reader';
import { typeSystemView } from '@organon/directory/view';

const port = Number(process.env.DOCTRINE_PORT ?? 3388);
const origin = 'http://127.0.0.1:' + port;
const stylesheet = new URL('./style.css', import.meta.url);

const directoryStyle = new URL(import.meta.resolve('@organon/directory/style.css'));

createServer((req, res) => {
  res.setHeader('Cache-Control', 'no-store');
  res.setHeader('Content-Security-Policy', "default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; frame-ancestors 'none'");
  if (!['127.0.0.1:' + port, 'localhost:' + port].includes(req.headers.host ?? '')) return res.writeHead(403).end();
  try {
    if (req.method === 'POST' && req.url === results) {
      if (req.headers.origin !== 'http://' + req.headers.host) return res.writeHead(403).end();
      runDirectory();
      return res.writeHead(303, { Location: results }).end();
    }
    if (req.method !== 'GET' && req.method !== 'HEAD') return res.writeHead(405, { Allow: 'GET, HEAD' }).end();
    const url = new URL(origin + (req.url ?? '/'));
    const { pathname, searchParams } = url;
    // Keep existing reading bookmarks and their section anchors working.
    if (pathname === '/oculus' || pathname.startsWith('/Doctrine/OCULUS/')) {
      const path = pathname === '/oculus' ? '/organon' : pathname.replace('/Doctrine/OCULUS/', '/Doctrine/ORGANON/');
      return res.writeHead(308, { Location: path + url.search }).end();
    }
    const query = pathname === '/' ? searchParams.get('q')?.trim() ?? '' : '';
    const paths = documents();
    const folders = new Set(['/exemplars', '/references', ...Array.from(paths, category)]);
    const home = pathname === '/' && !query;
    const browsing = typeRoute.test(pathname);
    const study = browsing || [exemplar, example, fixture, results].includes(pathname);
    let active = paths.has(pathname) ? category(pathname) : pathname;
    if (query) active = '';
    if (study) active = browsing ? types : exemplar;

    function send(body: React.ReactNode, status = 200, navigation?: React.ReactNode) {
      const page = <html lang="en">
        <head>
          <meta charSet="utf-8" />
          <meta name="viewport" content="width=device-width, initial-scale=1" />
          <title>{'Doctrine · ' + (home ? 'Organon' : query || pathname.split('/').at(-1))}</title>
          {navigation && <style>{readFileSync(directoryStyle, 'utf8')}</style>}
          <style>{readFileSync(stylesheet, 'utf8')}</style>
        </head>
        <body>
          <header>
            <a href="/">Doctrine</a><span>Organon</span>
            <form action="/" role="search">
              <input type="search" name="q" aria-label="Search Doctrine" placeholder="Search Doctrine" defaultValue={query} />
            </form>
          </header>
          <main>
            {navigation ?? <Directory folders={folders} selected={active} />}
            <section className="content">{study && <Study path={browsing ? types : pathname} />}{body}</section>
          </main>
          <footer>{browsing ? 'Read only · ' + dataset + '/.frame' : 'gds/Doctrine'}</footer>
        </body>
      </html>;
      const html = renderToStaticMarkup(page);
      res.writeHead(status, { 'Content-Type': 'text/html; charset=utf-8' }).end('<!doctype html>' + html);
    }

    if (browsing) {
      if (!existsSync(dataset + '/.frame')) return send(<p>Run the example to create the Directory fixture.</p>, 404);
      if (!existsSync(addonPath)) return send(<p>The Rust reader is missing. See <code>gds/Directory/README.md</code> for the addon build.</p>, 503);
      try {
        const view = typeSystemView(openRustDirectory(dataset), url);
        return send(view.body, view.status, view.navigation);
      } catch (error) {
        console.error(error);
        return send(<p role="alert">Could not read the Directory fixture at {pathname}.</p>, 503);
      }
    }
    if (pathname === results) return send(null);
    if (!home && folders.has(pathname)) {
      return send(<Library folder={pathname} query={query} entries={listings(paths, pathname, query)} />);
    }
    const file = home ? index : pathname;
    if (!paths.has(file)) return send(<p>Document unavailable. <a href="/">Reading guide</a></p>, 404);
    const text = readDocument(file);
    send(<article>
      {home && <h1>Organon</h1>}
      <div className="source">{home ? <a href={index + '#organon'}>Reading guide · INDEX.md</a> : 'gds' + file}</div>
      <Reader path={file} paths={paths} text={home ? guide(text) : text} />
    </article>);
  } catch (error) {
    console.error(error);
    res.writeHead(500).end('Could not read Doctrine.');
  }
}).listen(port, '127.0.0.1', () => console.log('Doctrine · ' + origin));
