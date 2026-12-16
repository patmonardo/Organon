// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { analyticsGuides } from '@model/analytics';
import { shellManual } from '@model/shell-manual';
import Analytics from '../(controller)/analytics/page';
import { GET } from '../(controller)/analytics/context/route';
import { GET as legacyGET } from '../(controller)/baseframe/context/route';
import { ShellManualView } from './shell-manual';

afterEach(cleanup);

it('presents analytic workflows and keeps the BaseFrame recordings distinct', () => {
  render(<Analytics />);
  expect(screen.getByRole('heading', { name: 'Analytics' })).toBeTruthy();
  expect(screen.getByRole('link', { name: /Open Analytics GQL/ }).getAttribute('href')).toBe('/analytics/gql');
  expect(screen.getByRole('link', { name: /View Shell example/ }).getAttribute('href'))
    .toBe('/doctrine/shell?component=analytics.execute');
  expect(screen.getByRole('link', { name: 'Agent context' }).getAttribute('href'))
    .toBe('/analytics/context?study=walks&row=0');
  expect(screen.getByRole('link', { name: 'Shell · Analytics' }).getAttribute('href'))
    .toBe('/doctrine/shell?namespace=shell.analytics');
  expect(analyticsGuides.map(g => g.operator)).toEqual(['shell.analytics.gql', 'shell.analytics.execute']);
  expect(legacyGET).toBe(GET);
});

it('opens Shell on the Analytics namespace', () => {
  render(<ShellManualView manual={shellManual} initial="shell.analytics" />);
  expect(screen.getByRole('searchbox')).toHaveProperty('value', 'shell.analytics');
  const options = screen.getAllByRole('option', { hidden: true });
  expect(options.map(option => option.textContent).sort()).toEqual(
    shellManual.components.filter(c => c.intension === 'analytic').map(c => c.name).sort(),
  );
});
