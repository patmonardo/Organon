import { renderToStaticMarkup as html } from 'react-dom/server';
import { expect, it, vi } from 'vitest';
import { Navigation } from '../examples/studio/app/graphics/navigation';
import { ListShapeSchema } from '../src/schema/list';
import { TableShapeSchema } from '../src/schema/table';
import {
  Avatar, AvatarSchema, BreadcrumbsRenderer, CountBars, DisplayListSchema, LinkSchema, ListRenderer, NavLinksRenderer,
  RecordForm, RecordFormSchema, TableRenderer, TokenStrip, renderList,
} from '../src/graphics';

vi.mock('next/navigation', () => ({
  usePathname: () => '/contacts/42/edit',
  useSearchParams: () => new URLSearchParams('query=tea&page=2'),
  useRouter: () => ({ replace: vi.fn() }),
}));

const items = Array.from({ length: 12 }, (_, i) => ({
  id: String(i), content: { id: 'internal-key', name: 'Contact ' + (i + 1) },
}));

it('keeps every row in static SDK lists and adapts nested link layouts', () => {
  const list = ListShapeSchema.parse({
    id: 'contacts', name: 'Contacts', fields: [], items, layout: { id: 'grid', type: 'grid' },
    relations: [{ id: 'add', name: 'Add', fields: [], type: 'action',
      layout: { id: 'create', href: '/contacts/create', label: 'Create' } },
      { id: 'delete', name: 'Delete', fields: [], type: 'action',
        layout: { id: 'delete', href: '/contacts/delete', label: 'Delete', disabled: true } }],
  });
  const markup = html(<ListRenderer list={list} />);
  expect(markup).toContain('aria-label="Contacts"');
  expect(markup).toContain('Contact 12');
  expect(markup).toContain('href="/contacts/create"');
  expect(markup).not.toContain('/contacts/delete');
  expect(markup).not.toContain('internal-key');
  expect(markup).not.toContain('role="status"');
  const paged = ListShapeSchema.parse({ ...list, navigation: { pagination: true, pageSize: 3 } });
  expect(html(<ListRenderer list={paged} />)).toContain('1–3 of 12');
});

it('accepts the flat Dashboard shape and rejects invalid links and ambiguous rows', () => {
  const list = { items, label: 'Contacts', layout: { type: 'linear' as const } };
  expect(html(renderList(list))).toBe(html(<ListRenderer list={list} />));
  expect(DisplayListSchema.safeParse({ ...list, items: [items[0], items[0]] }).success).toBe(false);
  expect(LinkSchema.safeParse({ label: 'Bad', href: 'javascript:alert(1)' }).success).toBe(false);
});

it('preserves SDK table callbacks and the shared Search and Pagination URL', () => {
  const shape = TableShapeSchema.parse({
    layout: { title: 'Contacts' }, state: { status: 'success', totalPages: 3 },
    columns: [{ key: 'name', label: 'Name' }],
    actions: [{ id: 'remove', type: 'delete', variant: 'danger' }],
  });
  const markup = html(<TableRenderer shape={shape} data={[{ id: '1', name: 'Ada' }]}
    renderCell={(column, row) => <b>{String(row[column.key])}</b>}
    renderActions={(_, actions) => <button>{actions[0].id}</button>} />);
  expect(markup).toContain('<b>Ada</b>');
  expect(markup).toContain('<button>remove</button>');
  expect(markup).toContain('aria-label="Search contacts"');
  expect(markup).toContain('href="/contacts/42/edit?query=tea&amp;page=3"');
  expect(markup).toContain('data-label="Name"');
  expect(html(<TableRenderer shape={shape} data={[]} />)).toContain('No contacts to display.');
});

it('renders a Zod record Form through the same JSX adapter as Doctrine', () => {
  const shape = RecordFormSchema.parse({
    layout: { title: 'Corpus', columns: 'single', actions: [] },
    fields: [{ id: 'text', type: 'textarea', label: 'Text', required: true, maxLength: 50 }],
    state: { status: 'idle' },
  });
  const markup = html(<RecordForm shape={shape} values={{ text: 'Śiva & café' }}
    saveAction={async draft => draft} cancelAction={async () => {}} />);
  expect(markup).toContain('for="text"');
  expect(markup).toContain('Śiva &amp; café</textarea>');
});

it('accepts a local avatar and falls back to initials without requiring a Customer', () => {
  expect(AvatarSchema.safeParse({ src: '/ada.png', alt: '', size: { width: 32, height: 32 } }).success).toBe(true);
  expect(html(<Avatar shape={null} name="Ada Lovelace" />)).toContain('>AL</span>');
});

it('marks only the nearest active route and removes disabled navigation targets', () => {
  const links = html(<NavLinksRenderer items={[
    { name: 'Contacts', href: '/contacts' },
    { name: 'Ada', href: '/contacts/42' },
    { name: 'Edit', href: '/contacts/42/edit', disabled: true },
  ]} />);
  expect(links.match(/aria-current="page"/g)).toHaveLength(1);
  expect(links).toMatch(/<a (?=[^>]*href="\/contacts\/42")(?=[^>]*aria-current="page")/);
  expect(links).not.toContain('href="/contacts/42/edit"');
  expect(links).toContain('aria-disabled="true"');
  const trail = html(<BreadcrumbsRenderer breadcrumbs={[
    { label: 'Contacts', href: '/contacts' },
    { label: 'Ada', href: '/contacts/42', active: true },
  ]} />);
  expect(trail).toContain('aria-current="page"');
  expect(trail).toContain('aria-hidden="true"');
});

it('places Catalog before Runtime and Monitor and groups the installed design and operations tools', () => {
  const nav = html(<Navigation />);
  const labels = [...nav.matchAll(/<span>([^<]+)<\/span><\/a>/g)];
  expect(labels.map(match => match[1]).slice(0, 8)).toEqual([
    'Dashboard', 'Catalog', 'Runtime', 'Monitor', 'Logic', 'Model', 'Agent', 'Shell',
  ]);
  expect([...nav.matchAll(/<h2 [^>]*>([^<]+)<\/h2>/g)].map(match => match[1]))
    .toEqual(['Design', 'Operations', 'Examples']);
});

it('distinguishes repeated tokens by occurrence and preserves gaps after multibyte text', () => {
  const tokens = [{ text: 'café', start: 1, end: 6 }, { text: 'café', start: 8, end: 13 }];
  const markup = html(<TokenStrip source={' café\n café '} tokens={tokens} selected={1} onSelect={() => {}} />);
  expect(markup).toContain('aria-label="Token 1 · café" aria-pressed="false"');
  expect(markup).toContain('aria-label="Token 2 · café" aria-pressed="true"');
  expect(markup).toContain('</button>\n <button');
  expect(markup).toContain('[8, 13)');
  expect(markup).toContain('5 of 14 bytes');
});

it('uses stable count identities and scales each bar to the maximum, even for unsorted or empty counts', () => {
  const render = (counts: number[]) => html(<CountBars label="Frequencies" selected="b" onSelect={() => {}}
    items={counts.map((count, i) => ({ id: ['a', 'b', 'c'][i], label: 'term', count }))} />);
  const markup = render([2, 4, 0]);
  expect(markup).toContain('aria-label="Frequencies"');
  expect(markup.match(/aria-pressed="true"/g)).toHaveLength(1);
  expect(markup.match(/width:[0-9]+%/g)).toEqual(['width:50%', 'width:100%', 'width:0%']);
  expect(render([0, 0])).not.toMatch(/NaN|Infinity/);
});
