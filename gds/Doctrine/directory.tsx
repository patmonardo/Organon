import { exemplar, types, type listings } from './library.js';

const names: Record<string, string> = {
  '/': 'Reading guide', dataframe: 'DataFrame', 'gds-kernel': 'GDS Kernel',
};

function label(path: string) {
  if (path === '/') return names[path];
  return path.slice(1).split('/').map(name =>
    names[name] ?? name[0].toUpperCase() + name.slice(1)).join(' / ');
}

export function Directory({ folders, selected }: { folders: Set<string>; selected: string }) {
  function link(path: string, title?: string) {
    return <a key={path} href={path} aria-current={selected === path ? 'page' : undefined}>
      {title ?? label(path).split(' / ').at(-1)}
    </a>;
  }
  return <nav className="directory" aria-label="Doctrine">
    <section>
      <h2>Doctrine</h2>
      {link('/organon')}{link('/')}{link('/notes')}
    </section>
    {['/exemplars', '/references'].map(root => <section key={root}>
      <h2>{link(root)}</h2>
      {root === '/exemplars' && <>{link(exemplar, 'Open a Dataset')}{link(types, 'Type System')}</>}
      {[...folders].filter(path => path.startsWith(root + '/')).sort().map(path => link(path))}
    </section>)}
  </nav>;
}

export function Library({ folder, query, entries }: {
  folder: string; query: string; entries: ReturnType<typeof listings>;
}) {
  return <>
    <h1>{query ? 'Results for “' + query + '”' : label(folder)}</h1>
    {entries.length === 0 && <p>No matching texts.</p>}
    {entries.map(({ path, title, group }, i) => <div key={path}>
      {group !== folder && group !== entries[i - 1]?.group && <h2>{label(group)}</h2>}
      <a className="entry" href={path}>{title}</a>
    </div>)}
  </>;
}
