// @vitest-environment jsdom
import { createHash } from 'node:crypto';
import { readFileSync, existsSync } from 'node:fs';
import { afterEach, expect, it } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { DocumentStudy } from '@data/schema/document-study';
import { chapters, documents, fixture, lesson } from '@model/document-study';
import Documents from '../(controller)/doctrine/documents/page';
import { GET } from '../(controller)/doctrine/documents/context/route';

afterEach(cleanup);
const click = (name: RegExp | string) => fireEvent.click(screen.getByRole('button', { name }));
const base = 'http://localhost/doctrine/documents/context';

it('keeps all nine reading questions paired with their Rust examples and checks the recorded domain', () => {
  const entries = chapters.flatMap(c => c.entries);
  expect(entries.map(e => e.component)).toEqual(['Node', 'Link', 'Path', 'Model', 'Feature', 'Plan', 'Corpus', 'Language', 'Logic']);
  expect(new Set(entries.map(e => e.example)).size).toBe(9);
  for (const entry of entries) expect(existsSync('../../gds/examples.old/' + entry.example + '.rs')).toBe(true);
  expect(lesson.text).toContain(fixture);
  const root = '../../gds/fixtures.old/collections/dataset/dataset_oculus/';
  const lines = ['fileid\tis_mammal'];
  for (const doc of documents.documents) {
    const text = readFileSync(root + 'sources/' + doc.id, 'utf8');
    expect(doc.text).toBe(text);
    expect(doc.source).toBe('sha256:' + createHash('sha256').update(text).digest('hex'));
    lines.push(doc.id + '\t' + (documents.runs.dog.conclusion.values[doc.id] ?? 'undetermined'));
  }
  expect(lines.join('\n') + '\n').toBe(readFileSync(root + 'expected-mammal.tsv', 'utf8'));
});

it('keeps the selected document through independent fits and changes the evidence with the Frame', async () => {
  render(<Documents />);
  const evidence = async () => {
    const href = screen.getByRole('link', { name: 'Agent evidence' }).getAttribute('href')!;
    return GET(new Request(new URL(href, base))).json();
  };
  const dog = await evidence();
  expect(dog.selected).toMatchObject({ feature: 'is_dog', value: false, result: null, document: { id: '02-cat.txt' } });
  expect(dog.context.facts[2].value.value).toBeNull();
  expect(screen.getByText(/counterexample to the universal/)).toBeTruthy();
  click('Cat → Mammal');
  const cat = await evidence();
  expect(cat.selected.document).toEqual(dog.selected.document);
  expect(cat.selected).toMatchObject({ feature: 'is_cat', value: true, result: true });
  expect(cat.context.facts[2]).toMatchObject({ provenance: 'inferred', value: { value: true } });
  expect(screen.getByText(/witnesses the existential/)).toBeTruthy();
  click(/MetaFrame/);
  expect(screen.getByText(dog.selected.refusal.ground)).toBeTruthy();
  expect(screen.getByText(/How far does a refusal/)).toBeTruthy();
  click('Inspect 03-dog.txt');
  click(/BaseFrame/);
  expect(screen.getByText(/shares its source with 01-dog.txt/)).toBeTruthy();
  expect((await evidence()).selected.result).toBeNull();
  expect(screen.getByText(/Can we read a reference backwards/)).toBeTruthy();
});

it('refuses unknown selections, swapped evidence and conclusions without a positive premise', () => {
  for (const params of ['document=missing', 'premise=bird', 'premise=cat&premise=dog', 'document=a&document=b']) {
    expect(GET(new Request(base + '?' + params)).status).toBe(400);
  }
  const wrong = structuredClone(documents);
  wrong.runs.dog.conclusion.values['02-cat.txt'] = 'true';
  expect(DocumentStudy.safeParse(wrong).success).toBe(false);
  const swapped = structuredClone(documents);
  swapped.runs.cat.conclusion = swapped.runs.dog.conclusion;
  expect(DocumentStudy.safeParse(swapped).success).toBe(false);
});
