import { expect, it } from 'vitest';
import { componentEntries, componentHref, componentSummary, components } from '../examples/studio/app/data/metaframe/components';
import { initialScript } from '../src/sdsl/metaframe/script';
import { parseScript } from '../src/sdsl/metaframe';

it('links the three MetaFrame Components without confusing a trained Model with the Model Component', () => {
  const entries = components.map(name => ({
    type: 'component', frame: 'MetaFrame', name, tables: [], objectIndex: null,
  }));
  expect(componentEntries([
    { type: 'model', name: 'model', family: 'classifier' },
    ...entries, { ...entries[0], frame: 'BaseFrame' }, { ...entries[1], name: 'node' },
  ])).toEqual(entries);
  expect(components.map(componentHref)).toEqual([
    '/metaframe?component=model', '/metaframe?component=feature', '/metaframe?component=plan',
  ]);
  expect(componentEntries([])).toEqual([]);
});

it('summarizes the current declaration before any Kernel decisions', () => {
  const program = parseScript(initialScript);
  expect(componentSummary(program)).toEqual({
    model: 'terms · noun', feature: '4 proposed', plan: 'Filter · 3 columns',
  });
  expect(componentSummary(parseScript(initialScript.replace('"noun"', '"verb"'))).model).toBe('terms · verb');
});
