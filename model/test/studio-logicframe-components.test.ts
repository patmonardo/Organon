import { expect, it } from 'vitest';
import { editScript, initialScript, parseScript, type Result } from '../src/sdsl/logicframe';
import { componentLinks } from '../examples/studio/app/data/frame-components';
import { componentEntries, componentSummary, evidence } from '../examples/studio/app/data/logicframe/components';

it('opens the nine Component editors from their owning Frames', () => {
  expect(['DataFrame', 'BaseFrame', 'MetaFrame', 'LogicFrame', 'GraphFrame'].map(frame =>
    componentLinks(frame).map(c => c.name))).toEqual([
    [], ['node', 'link', 'path'], ['model', 'feature', 'plan'], ['corpus', 'language', 'logic'], [],
  ]);
  expect(componentLinks('LogicFrame').map(c => c.href)).toEqual([
    '/logicframe?component=corpus', '/logicframe?component=language', '/logicframe?component=logic',
  ]);
});

it('edits LF arguments without replacing the authored declaration', () => {
  const source = `// Example
const claim = logic_frame(['a', 'a',], 7,).evaluate(["exists x.Long(x)",]);`;
  const doc = editScript(source, { component: 'corpus', index: 1, text: '🌐 "test"\n' });
  const threshold = editScript(doc, { component: 'language', threshold: 0 });
  const script = editScript(threshold, { component: 'logic', formulas: ['exists x.Long(x)', 'all x.Long(x)'] });
  expect(script.startsWith("// Example\nconst claim = logic_frame(['a', ")).toBe(true);
  expect(parseScript(script)).toEqual({
    documents: ['a', '🌐 "test"\n'], threshold: 0, formulas: ['exists x.Long(x)', 'all x.Long(x)'],
  });
  expect(() => editScript(script, { component: 'language', threshold: 4097 })).toThrow();
  expect(() => editScript(script, { component: 'logic', formulas: [] })).toThrow();
});

it('retains duplicate texts and renumbers documents on deletion', () => {
  const appended = editScript(initialScript, { component: 'corpus', index: 4, text: 'café' });
  expect(parseScript(appended).documents[4]).toBe('café');
  const remove = (script: string, index: number) => editScript(script, { component: 'corpus', index, text: null });
  expect(remove(appended, 4)).toBe(initialScript);
  expect(parseScript(remove(appended, 0)).documents).toEqual(['judgment', 'syllogism', 'idea', 'café']);
  const one = remove(remove(remove(initialScript, 1), 1), 1);
  expect(() => remove(one, 0)).toThrow(/at least one/);
});

it('attributes witnesses and counterexamples to returned document IDs', () => {
  const program = parseScript(initialScript);
  const rows = program.documents.map((text, i) => ({ id: 'doc/' + i, text, length: text.length, long: text.length > 7 }));
  const claims: Result['claims'] = [{ formula: 'all x.Long(x)', truth: false }, { formula: 'exists x.Long(x)', truth: true }];
  expect(componentSummary(program, { rows, claims }).logic).toBe('1 of 2 true');
  expect(evidence(claims[0].formula, rows)).toContain('Counterexample · doc/0');
  expect(evidence(claims[1].formula, rows)).toContain('Witness · doc/1');
  expect(evidence(claims[0].formula, rows.filter(r => r.long))).toContain('Every document');
  expect(evidence(claims[1].formula, rows.filter(r => !r.long))).toContain('No document');
});

it('selects the three LogicFrame storage schemas independently of inline programs', () => {
  const entries = ['corpus', 'language', 'logic'].map(name => ({
    type: 'component', frame: 'LogicFrame', name, tables: [], objectIndex: null,
  }));
  expect(componentEntries([
    { ...entries[0], frame: 'MetaFrame' }, { ...entries[1], name: 'model' },
    { ...entries[1], name: 'unknown' }, { ...entries[2], tables: null },
    parseScript(initialScript), ...entries,
  ])).toEqual(entries);
  expect(componentEntries([])).toEqual([]);
});
