// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { BaseFrameStudies } from '@data/schema/baseframe';
import { notation, reading, studies } from '@model/baseframe';
import { observationNotation } from '@sdk/sdsl/baseframe/observation';
import { GET } from '../(controller)/analytics/context/route';
import { BaseFrameView } from './baseframe';

const click = (name: string) => fireEvent.click(screen.getByRole('button', { name }));
const context = () => {
  const href = screen.getByRole('link', { name: 'Agent context' }).getAttribute('href')!;
  return GET(new Request(new URL(href, 'http://localhost'))).json();
};
afterEach(cleanup);

it('keeps the recorded studies distinct when Directory exercises move or readings are missing', () => {
  const queries = reading.lesson!.queries;
  expect(observationNotation([...queries].reverse())).toEqual(notation);
  expect(() => observationNotation([notation.walks])).toThrow(/unigram/);
  expect(() => observationNotation([...queries, notation.walks])).toThrow(/Token walk/);
  expect(() => observationNotation([notation.walks + '\n' + notation.surprisal])).toThrow(/separate/);
});

it('follows both walks through one Token with the original Doctrine notation and Polars plans', async () => {
  render(<BaseFrameView studies={studies} notation={notation} reading={reading} />);
  expect(screen.getByText(/MATCH \(t:Token\)-/).textContent).toBe(notation.walks);
  expect(screen.getByText(/Two analyses of one Token/)).toBeTruthy();
  for (const [first, second] of [['a', 'b'], ['b', 'a']]) {
    click('Out via ' + first + ', back via ' + second);
    const agent = await context();
    expect(agent.context.facts[0].value.rows[agent.selectedRow]).toEqual({ token: 't1', first, lemma: 'run', second });
    expect(screen.getByRole('img').getAttribute('aria-label')).toBe('runs to run via ' + first + ', back via ' + second);
  }
  for (const mode of ['authored', 'optimized'] as const) {
    click(mode === 'authored' ? 'Authored plan' : 'Optimized plan');
    expect(screen.getByRole('region', { name: 'Recorded BaseFrame studies' }).querySelector('pre[aria-label]')?.textContent).toBe(studies.walks.plan[mode]);
  }
  expect(studies.walks.plan.result).toBe(studies.walks.plan.replay);
});

it('traces two bits to two of eight Tokens and resets the selection when changing studies', async () => {
  render(<BaseFrameView studies={studies} notation={notation} reading={reading} />);
  click('Unigram surprisal');
  expect(screen.getByText(/WITH t.word AS word/).textContent).toBe(notation.surprisal);
  click('sing 2 bits');
  for (const id of ['t2', 't6']) {
    expect(screen.getByRole('button', { name: id + ' sing' }).getAttribute('aria-pressed')).toBe('true');
  }
  expect(screen.getByText('−log₂(2 / 8) = 2 bits')).toBeTruthy();
  const agent = await context();
  expect(agent.study).toBe('surprisal');
  expect(agent.notation).toBe(notation.surprisal);
  expect(agent.context.facts[0].value.rows[agent.selectedRow]).toEqual({
    word: 'sing', count: 2, probability: 0.25, bits: 2, ids: ['t2', 't6'],
  });
  click('t8 rest');
  expect(screen.getByText('−log₂(1 / 8) = 3 bits')).toBeTruthy();
  click('Token and Lemma');
  expect((await context()).selectedRow).toBe(0);
  expect(studies.surprisal.plan.result).toBe(studies.surprisal.plan.replay);
});

it('rejects a reused Link, a missing occurrence and unknown Agent selections', () => {
  const reused = structuredClone(studies);
  reused.walks.rows[0].second = reused.walks.rows[0].first;
  expect(BaseFrameStudies.safeParse(reused).success).toBe(false);
  const omitted = structuredClone(studies);
  omitted.surprisal.rows[0].ids.pop();
  expect(BaseFrameStudies.safeParse(omitted).success).toBe(false);
  for (const query of ['study=unknown', 'row=-1', 'study=walks&row=2']) {
    expect(GET(new Request('http://localhost/analytics/context?' + query)).status).toBe(400);
  }
});
