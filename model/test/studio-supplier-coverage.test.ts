import { expect, it } from 'vitest';
import { coverage, directory, initial } from '../examples/studio/app/data/metaframe/supplier-coverage';
import * as MF from '../src/sdsl/metaframe';

it('recommends precisely the suppliers that strictly increase coverage for every selection', () => {
  expect(coverage(initial).gaps).toEqual(['Boxes']);
  expect(coverage(initial).candidates.map(c => c.id)).toEqual(['fir']);
  for (let mask = 0; mask < 2 ** directory.length; mask++) {
    const active = directory.filter((_, i) => mask & (1 << i)).map(s => s.id);
    const { candidates, gaps } = coverage(active);
    for (const { id } of directory) {
      const after = coverage([...active, id]).gaps;
      const candidate = candidates.find(c => c.id === id);
      expect(!!candidate).toBe(after.length < gaps.length);
      expect(new Set(candidate?.fills)).toEqual(new Set(gaps.filter(gap => !after.includes(gap))));
    }
  }
});

it('keeps relations explicit and part-of-speech constraints on taggers', () => {
  const script = `const offers = tbl_def({
    supplier: str(["a","a","b"]), product: str(["pen","ink","ink"])
  });
  meta_frame(offers, model("offers"), [feature("active",col("supplier").eq("a"))],
    plan().relation("supplier","product","active").project("supplier","product","active"));`;
  const program = MF.parseScript(script);
  expect(program.model).toEqual({ id: 'offers' });
  expect(program.plan.image).toEqual({
    input: 'supplier', output: 'product', predicates: ['active'], relation: true,
  });
  expect(MF.parseScript(script.replace('.relation(', '.image(')).plan.image?.relation).toBeUndefined();
  expect(() => MF.parseScript(script.replace('.eq("a")', '.eq("a"), "verb"'))).toThrow(/tagger/);
});

it('adding a supplier can only shrink the set of candidates for the remaining gaps', () => {
  for (let mask = 0; mask < 2 ** directory.length; mask++) {
    const active = directory.filter((_, i) => mask & (1 << i)).map(s => s.id);
    const before = new Set(coverage(active).candidates.map(s => s.id));
    for (const { id } of directory) {
      if (active.includes(id)) continue;
      const after = coverage([...active, id]).candidates;
      expect(after.every(candidate => before.has(candidate.id))).toBe(true);
    }
  }
});
