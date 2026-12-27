import * as React from 'react';
export type DirectoryItem = {
  path: string;
  name: string;
  kind: string;
  href: string;
};

// The application supplies navigation. Rendering the list performs no lookup.
export function DirectoryList({ items, selected }: {
  items: readonly DirectoryItem[];
  selected?: string;
}) {
  return <ul className="directory-list">
    {items.map(item => <li key={item.path}>
      <a href={item.href} aria-current={item.path === selected ? 'true' : undefined}>
        <span>{item.name}</span>
        <small>{item.kind}</small>
        <code>{item.path}</code>
      </a>
    </li>)}
  </ul>;
}
