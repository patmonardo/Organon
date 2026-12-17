// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { shellManual, referralPipeline } from '@model/shell-manual';
import { GET } from '../(controller)/doctrine/shell/context/route';
import { ShellManualView } from './shell-manual';

afterEach(cleanup);
const click = (name: string | RegExp) => fireEvent.click(screen.getByRole('button', { name }));

it('shows the calls and settings behind a pipeline, including the handoff', () => {
  render(<ShellManualView manual={shellManual} />);
  expect(screen.getByRole('heading', { level: 1, name: 'Shell' })).toBeTruthy();
  expect(screen.getByRole('link', { name: 'Automation' }).getAttribute('href')).toBe('/automation');
  expect(screen.getByRole('link', { name: 'Forms' }).getAttribute('href')).toBe('/forms');
  expect(screen.getByRole('heading', { name: 'fastrp' })).toBeTruthy();
  expect(screen.getByText('bash gds/Doctrine/workbench.sh run cluster')).toBeTruthy();
  click(/kmeans · stream/);
  expect(screen.getByRole('heading', { name: 'kmeans' })).toBeTruthy();
  expect(screen.getByText(/Both steps must use the same name/)).toBeTruthy();
  expect(window.location.search).toBe('?component=kmeans');
  click('Predict node labels');
  expect(screen.getByRole('heading', { name: 'node_classification.train' })).toBeTruthy();
  click(/node_classification.predict · stream/);
  expect(screen.getByText(/Return class probabilities/)).toBeTruthy();
});

it('names the Shell operation HOL and keeps Logic in the LogicFrame', () => {
  render(<ShellManualView manual={shellManual} initial="analytics.hol" />);
  expect(screen.getByRole('heading', { name: 'analytics.hol' })).toBeTruthy();
  expect(shellManual.components.find(c => c.name === 'analytics.hol')?.operator).toBe('shell.analytics.hol');
  expect(screen.getByText(/LogicFrame reports which modules Logic/)).toBeTruthy();
});

it('offers both SML inputs under one Shell component', () => {
  render(<ShellManualView manual={shellManual} initial="analytics.sml" />);
  expect(screen.getByRole('heading', { name: 'analytics.sml' })).toBeTruthy();
  expect(screen.getByRole('link', { name: /Build a Model/ }).getAttribute('href')).toBe('/doctrine?view=model');
  expect(screen.getByRole('link', { name: /Measure a GQL result/ }).getAttribute('href')).toBe('/analytics/gql?model=measure');
});

it('distinguishes registry entries from examples and filters by purpose or family', () => {
  render(<ShellManualView manual={shellManual} initial="oculus.execute" />);
  expect(screen.getByRole('heading', { name: 'analytics.execute' })).toBeTruthy();
  expect(screen.getByText('bash gds/Doctrine/workbench.sh run documents')).toBeTruthy();
  click('Analytics');
  const search = screen.getByRole('searchbox');
  fireEvent.change(search, { target: { value: 'compile' } });
  expect(screen.getByRole('heading', { name: 'analytics.compile' })).toBeTruthy();
  expect(screen.queryByRole('button', { name: 'Copy command' })).toBeNull();
  fireEvent.change(search, { target: { value: 'routes' } });
  click('Clear filters');
  fireEvent.change(search, { target: { value: 'least-cost' } });
  expect(screen.getByRole('heading', { name: 'dijkstra' })).toBeTruthy();
  click('Query referral links');
  expect(screen.getByRole('link', { name: 'Open Analytics GQL' }).getAttribute('href')).toBe('/analytics/gql');
  expect(screen.getByText('bash gds/Doctrine/workbench.sh run gql')).toBeTruthy();
  click('Rank contact referrals');
  expect(screen.getByRole('link', { name: 'Open in Automation' }).getAttribute('href')).toBe('/automation?pipeline=referrals');
});

it('shares a complete, uniquely named registry and the same guides with the Agent', async () => {
  const { components, guides } = shellManual;
  const { context, guides: agentGuides } = await GET().json();
  expect(new Set(components.map(c => c.name)).size).toBe(components.length);
  expect(context.facts.map((f: { value: { name: string } }) => f.value.name)).toEqual(components.map(c => c.name));
  expect(agentGuides).toEqual(guides);
  expect(components.filter(c => c.intension === 'analytic').every(c => c.name.startsWith('analytics.'))).toBe(true);
  expect(JSON.stringify({ context, agentGuides })).not.toMatch(/oculus/i);
  expect(guides.map(g => g.id).sort()).toEqual(['classify', 'cluster', 'documents', 'gql', 'referrals']);
  expect(referralPipeline().map(s => JSON.parse(s.settings))).toEqual([{ maxIterations: 50, mutateProperty: 'rank' }, {}]);
});

it('finds qualified operators and follows the comparisons in Doctrine', () => {
  render(<ShellManualView manual={shellManual} initial="shell.analytics.gql" />);
  expect(screen.getByText('shell.analytics.gql')).toBeTruthy();
  click('Inspect analytics.execute');
  expect(screen.getByText('shell.analytics.execute')).toBeTruthy();
  const search = screen.getByRole('searchbox');
  fireEvent.change(search, { target: { value: 'algo.scc' } });
  expect(screen.getByText('Does link direction matter?')).toBeTruthy();
  click('Inspect wcc');
  expect(screen.getByText('algo.wcc')).toBeTruthy();
  fireEvent.change(search, { target: { value: 'breadth-first' } });
  expect(screen.getByText('algo.bfs')).toBeTruthy();
  click('Inspect dfs');
  expect(screen.getByText('algo.dfs')).toBeTruthy();
  expect(window.location.search).toBe('?component=dfs');
});

it('gives the Agent the same namespace, operator and comparison as the manual', async () => {
  const { context } = await GET().json();
  expect(context.facts).toContainEqual(expect.objectContaining({
    value: expect.objectContaining({
      name: 'analytics.gql', operator: 'shell.analytics.gql', namespace: 'shell.analytics',
      comparisons: shellManual.components.find(c => c.name === 'analytics.gql')?.comparisons,
    }),
  }));
});

it('shows the same two Kernel previews to the reader and the Agent', async () => {
  render(<ShellManualView manual={shellManual} initial="wcc" />);
  const { referralStudy } = await GET().json();
  const lesson = screen.getByRole('region', { name: 'Referral plan study' });
  expect(lesson.textContent).toContain(referralStudy.title);
  const evidence = () => JSON.parse(lesson.querySelector('pre')!.textContent!);
  expect(evidence().gdsl).toEqual(referralStudy.cases.mutate.gdsl);
  expect(evidence().gdsl.components[1].requires).toEqual([0]);
  expect(evidence().request.opInputs.pagerank.mutateProperty).toBe('rank');
  click('stream');
  expect(evidence().request).toEqual(referralStudy.cases.stream.request);
  expect(evidence().request.opInputs.pagerank).toEqual({ maxIterations: 50, mode: 'stream' });
  expect(evidence().gdsl.components[1].requires).toEqual([]);
  expect(lesson.textContent).toContain('No dependency');
  expect(evidence().request.program).toEqual(referralStudy.cases.mutate.request.program);
});

it('marks the worked pipeline and step when following a component link', () => {
  render(<ShellManualView manual={shellManual} initial="kmeans" />);
  const pipeline = screen.getByRole('button', { name: 'Cluster nodes by their links' });
  expect(pipeline.getAttribute('aria-pressed')).toBe('true');
  expect(screen.getByText('Step 2 of 2')).toBeTruthy();
  click(/fastrp · mutate/);
  expect(screen.getByText('Step 1 of 2')).toBeTruthy();
  click('Analyze documents');
  expect(pipeline.getAttribute('aria-pressed')).toBe('false');
  expect(screen.getByText('Step 1 of 1')).toBeTruthy();
  expect(screen.getByText('shell.analytics')).toBeTruthy();
});

it('cross-references application entry points even for a registry-only component', () => {
  render(<ShellManualView manual={shellManual} initial="dfs" />);
  const links = screen.getByRole('navigation', { name: 'Related applications' }).querySelectorAll('a');
  expect(Array.from(links, link => link.getAttribute('href'))).toEqual([
    '/analytics', '/algorithms', '/automation', '/forms',
  ]);
  expect(screen.queryByRole('group', { name: 'Execution order' })).toBeNull();
});
