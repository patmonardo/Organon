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

it('distinguishes registry entries from examples and filters by purpose or family', () => {
  render(<ShellManualView manual={shellManual} initial="oculus.execute" />);
  expect(screen.getByText('bash gds/Doctrine/workbench.sh run oculus')).toBeTruthy();
  click('Oculus');
  const search = screen.getByRole('searchbox');
  fireEvent.change(search, { target: { value: 'compile' } });
  expect(screen.getByRole('heading', { name: 'oculus.compile' })).toBeTruthy();
  expect(screen.queryByRole('button', { name: 'Copy command' })).toBeNull();
  fireEvent.change(search, { target: { value: 'routes' } });
  click('Clear filters');
  fireEvent.change(search, { target: { value: 'least-cost' } });
  expect(screen.getByRole('heading', { name: 'dijkstra' })).toBeTruthy();
  click('Rank contact referrals');
  expect(screen.getByRole('link', { name: 'Open in Algorithms' }).getAttribute('href')).toBe('/algorithms?pipeline=referrals');
});

it('shares a complete, uniquely named registry and the same guides with the Agent', async () => {
  const { components, guides } = shellManual;
  const { context, guides: agentGuides } = await GET().json();
  expect(new Set(components.map(c => c.name)).size).toBe(components.length);
  expect(context.facts.map((f: { value: { name: string } }) => f.value.name)).toEqual(components.map(c => c.name));
  expect(agentGuides).toEqual(guides);
  expect(guides.map(g => g.id).sort()).toEqual(['classify', 'cluster', 'oculus', 'referrals']);
  expect(referralPipeline().map(s => JSON.parse(s.settings))).toEqual([{ maxIterations: 50, mutateProperty: 'rank' }, {}]);
});
