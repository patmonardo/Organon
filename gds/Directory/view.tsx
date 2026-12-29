import * as React from 'react';
import { componentView, type openRustDirectory } from './rust-directory.js';
import { Directory, Table } from './rust-schemas.js';
import { Type } from './models.js';

export function typeSystemView(directory: ReturnType<typeof openRustDirectory>, url: URL) {
  const { pathname, searchParams } = url;
  let path = ['/', '/schemas'].includes(pathname) ? '/schemas/Schema' : pathname;
  function send(body: React.ReactNode, status = 200) {
    return { body, status, navigation: <Directory schemas={directory.schemas} path={path} /> };
  }
  const allModels = path === '/models' || path.startsWith('/models/tables/');
  const missing = () => send(<p>This entry is absent from the Directory.</p>, 404);
  if (allModels) {
    const prefix = '/schemas/MetaFrame/model/';
    const root = directory.schemas.find(s => s.specRoot && s.path.startsWith(prefix));
    if (!root) return missing();
    path = path === '/models' ? root.path : prefix + path.slice('/models/tables/'.length);
  }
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
  if (view.data === 'schema') {
    // A missing or damaged table must not hide its Directory declaration.
    let result;
    if (entry.selected.open) {
      try {
        result = directory.component(path, 'schema');
      } catch (error) {
        console.error(error);
      }
    }
    return send(<Table {...entry} view="schema" result={result} />);
  }
  const result = directory.component(path, view.data, Number(offset));
  return send(<Table {...entry} view={view.data} result={result} />);
}
