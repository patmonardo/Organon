import { expect, it, vi } from 'vitest';
import * as schema from '../src/schema';
import { FactSchema } from '../src/data/fact-store';
import { IdeaSchema } from '../src/sdsl/idea';
import { workbench } from '../workbench/idea';
import { defineRecord } from '../src/sdsl/record';

vi.mock('react', () => { throw new Error('The schema SDK loaded React'); });
vi.mock('react/jsx-runtime', () => { throw new Error('The schema SDK loaded JSX'); });

it('uses the same Fact contract in the Model SDK and the data service', () => {
  expect(FactSchema).toBe(schema.FactSchema);
  expect(schema.FactSchema.parse({
    id: 'fact-1', ground: 'contact-1', predicate: 'city', value: 'Portland', createdAtMs: 1,
  }).value).toBe('Portland');
});

it('projects a Logic-backed record into editor fields without reading any rows', () => {
  const { shape } = defineRecord({
    id: 'directory', title: 'Directory',
    classification: { genus: 'record', species: 'contact' },
    models: [{ id: 'contact', label: 'Contact' }],
    features: [
      { modelId: 'contact', id: 'email', label: 'Email', kind: 'email', required: true, maxLength: 80 },
      { modelId: 'contact', id: 'home', label: 'Address', kind: 'address', required: false, maxLength: 160 },
    ],
  });
  expect(shape.fields.map(schema.recordField)).toEqual([
    { id: 'email', label: 'Email', type: 'email', required: true, maxLength: 80 },
    { id: 'home', label: 'Address (optional)', type: 'textarea', required: false, maxLength: 160 },
  ]);
});

it('keeps control callbacks out of the stored Button and shares its constraints', () => {
  const onClick = vi.fn();
  const control = schema.defineButtonControl({ label: 'Edit', onClick });
  expect(control.onClick).toBe(onClick);
  expect(schema.ButtonControlSchema.safeParse({ ...control, onClick: 'invalid' }).success).toBe(false);
  expect(schema.ButtonShapeSchema.safeParse(control).success).toBe(false);
  const stored = schema.ButtonShapeSchema.parse({ ...control, id: 'edit' });
  expect(stored).not.toHaveProperty('onClick');
  expect(stored.variant).toBe(control.variant);
});

it('projects an SDK List and validates page links without React', () => {
  const list = schema.ListShapeSchema.parse({
    id: 'directory', name: 'Contacts', fields: [], layout: { id: 'page', compact: true },
    items: [{ id: 'a', content: { name: 'Ada' } }],
    relations: [{ id: 'create', name: 'Create', fields: [], type: 'action',
      layout: { id: 'add', label: 'New contact', href: '/contacts/create' } }],
  });
  const display = schema.displayList(list);
  expect(display.layout).toEqual({ type: 'linear', spacing: 'compact' });
  expect(display.relations?.[0]).toMatchObject({ label: 'New contact', href: '/contacts/create' });
  expect(schema.DisplayListSchema.safeParse({ ...display, items: [...list.items, ...list.items] }).success).toBe(false);
  expect(schema.LinkSchema.safeParse({ label: 'Unsafe', href: 'javascript:alert(1)' }).success).toBe(false);
});

it('keeps SDK image specifications and concrete avatar dimensions distinct', () => {
  const image = schema.ImageShapeSchema.parse({
    id: 'profile', name: 'Portrait', fields: [], src: 'https://example.org/photo.png',
    alt: 'Portrait', size: { width: 'auto', height: 'full' },
  });
  expect(schema.AvatarSchema.safeParse(image).success).toBe(false);
  const avatar = schema.AvatarSchema.parse({ src: '/photo.png', alt: image.alt, size: { width: 32, height: 32 } });
  expect(avatar.fit).toBe(image.fit);
  expect(avatar.quality).toBe(image.quality);
});

it('reads the Workbench Idea as SDSL without a React runtime or storage binding', () => {
  const idea = IdeaSchema.parse(workbench);
  if (idea.components[0].kind !== 'record') throw new Error('Expected a record Component');
  expect(idea.components[0].record.models[0].id).toBe('supplier');
  expect(idea.components[0].view?.primary).toBe('name');
  expect(IdeaSchema.safeParse({ ...workbench, name: ' ' }).success).toBe(false);
});
