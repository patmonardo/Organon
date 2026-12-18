import { isValidElement } from 'react';
import type { FormShape } from '@graphics/schema/form';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { expect, test } from 'vitest';
import { ProposalSchema, SortSchema } from '@data/schema/doctrine';
import { DoctrineView } from '@view/doctrine';
import { evaluate } from '@model/doctrine';
import { saveRecord } from '@controller/record';

const kernel = resolve('../../../target/debug/examples/dataset_doctrine');
const source = readFileSync('doctrine.gdsl', 'utf8');

test('Zod and the original Form agree on the declared sorts', async () => {
  const display = await new DoctrineView({ provides: 'Count' }).display('edit', 'jsx', {
    saveAction: async state => state, cancelAction: async () => {},
  });
  expect(display.status).toBe('success');
  if (!isValidElement<{ shape: FormShape }>(display.data)) throw Error('Missing React Form');
  const { shape } = display.data.props;
  expect(shape.fields[0].options?.map(o => o.value)).toEqual(SortSchema.options);
  const invalid = new FormData();
  invalid.set('provides', 'Unknown');
  const draft = await saveRecord(invalid, ProposalSchema, async () => { throw Error('unexpected write'); });
  expect(draft?.errors?.provides).toBeDefined();
});

test('review types the edge before Fit admits or refuses individual features', async () => {
  const input = { provides: 'Quantity' } as const;
  const prepared = await evaluate('review', input);
  expect(prepared.design).toBe(source);
  expect(prepared.receipt).toBeUndefined();
  expect(prepared.review.links.find(l => l.provider === 'citations')?.typing)
    .toEqual({ status: 'ill-typed', provides: 'Quantity', requires: 'Count' });
  const { receipt } = await evaluate('fit', input);
  expect(receipt?.admitted).toEqual(['citations', 'notes']);
  expect(receipt?.refusals.map(r => [r.feature, r.reason])).toEqual([
    ['references', 'ill-typed-dependency'], ['total', 'depends-on-refused'],
  ]);
  const good = await evaluate('fit', { provides: 'CitationCount' });
  expect(good.receipt?.columns.find(c => c.name === 'total')?.values).toEqual([8, 10, 12]);
});

test('compose a review-only app and verify the installed Dataset independently', () => {
  const dir = mkdtempSync(join(tmpdir(), 'doctrine-test-'));
  const candidate = join(dir, 'candidate');
  const invoke = (cwd: string, ...args: string[]) =>
    execFileSync(kernel, args, { cwd, encoding: 'utf8', stdio: 'pipe' });
  try {
    const study = source.replace('CitationCount Count Quantity', 'Count Quantity')
      .replace('procedure fit;', '').replace('derive Agent.Receipt = Agent.Model;', '')
      .replace('Agent.Review Agent.Receipt;', 'Agent.Review;');
    symlinkSync(resolve('components'), join(dir, 'components'));
    writeFileSync(join(dir, 'doctrine.gdsl'), study);
    invoke(dir, '--generate', candidate);
    expect(existsSync(join(candidate, 'app/(controller)/fit.ts'))).toBe(false);
    expect(existsSync(join(candidate, 'app/graphics/receipt.tsx'))).toBe(false);
    expect(readFileSync(join(candidate, 'app/data/schema/doctrine.ts'), 'utf8')).toContain('z.enum(["Count","Quantity"])');
    expect(JSON.parse(invoke(candidate, 'review', 'Count')).design).toBe(study);
    expect(() => invoke(candidate, 'fit', 'Count')).toThrow(/not a declared procedure/);
    expect(() => invoke(candidate, 'review', 'CitationCount')).toThrow(/Undeclared sort/);
    writeFileSync(join(dir, 'doctrine.gdsl'), source.replace('Agent.Form = Agent.Zod', 'Agent.Form = Doctrine'));
    expect(() => invoke(dir, '--generate', 'broken')).toThrow(/Invalid providers/);
    expect(existsSync(join(dir, 'broken'))).toBe(false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
