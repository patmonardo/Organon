// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { GET } from '../(controller)/workbench/context/route';
import { GET as formFacts } from '../(controller)/forms/context/route';
import { workbench, workbenchDesign } from '@model/workbench';
import NavLinks from '@graphics/list/navlinks';
import { WorkbenchView } from './workbench';

vi.mock('next/navigation', () => ({ usePathname: () => '/doctrine/shell' }));
afterEach(cleanup);

it('connects the referral counts and recorded scores without losing the selected contact', () => {
  render(<WorkbenchView model={workbench} />);
  expect(screen.getByRole('link', { name: /^Shell / }).getAttribute('href')).toBe('/doctrine/shell');
  const button = (name: string) => screen.getByRole('button', { name });
  expect(screen.getByText('Recorded example')).toBeTruthy();
  expect(screen.getByRole('link', { name: /Automation/ }).getAttribute('href')).toBe('/automation');
  expect(button('Astra 3').getAttribute('aria-pressed')).toBe('true');
  expect(screen.getByRole('link', { name: 'Open Analytics GQL' }).getAttribute('href')).toBe('/analytics/gql');
  fireEvent.keyDown(button('Select Bea'), { key: 'Enter' });
  expect(button('Bea 1').getAttribute('aria-pressed')).toBe('true');
  fireEvent.click(button('PageRank'));
  expect(button('Bea 1.5611').getAttribute('aria-pressed')).toBe('true');
  expect(screen.getByText(/Convergence was not reached/)).toBeTruthy();
  expect(screen.getByRole('link', { name: 'Open Algorithms' }).getAttribute('href')).toBe('/algorithms');
  fireEvent.click(button('Eli 0.1500'));
  expect(button('Select Eli').getAttribute('aria-pressed')).toBe('true');
  expect(screen.getByText('No incoming referrals for Eli')).toBeTruthy();
  expect(screen.getByRole('link', { name: 'Open business demo' }).getAttribute('href')).toBe('/dashboard');
});

it('shares the recorded evidence with the Agent', async () => {
  render(<WorkbenchView model={workbench} />);
  fireEvent.click(screen.getByRole('button', { name: 'Select Bea' }));
  fireEvent.click(screen.getByRole('button', { name: 'PageRank' }));
  const href = screen.getByRole('link', { name: 'Agent context' }).getAttribute('href')!;
  const { context, source, selection, design } = await GET(new Request(new URL(href, 'http://localhost'))).json();
  expect(selection).toEqual({ id: 1, name: 'Bea', measure: 'score', value: workbench.graph.contacts[1].score });
  expect(GET(new Request('http://localhost/workbench/context?contact=9')).status).toBe(400);
  expect(GET(new Request('http://localhost/workbench/context?measure=bogus')).status).toBe(400);
  expect(source).toBe('recording');
  expect(design).toEqual(workbenchDesign);
  expect(context.facts.map((fact: { value: unknown }) => fact.value)).toEqual([workbench.graph, workbench.catalog]);
});

it('keeps the business demo in the menu and selects only the most specific destination', () => {
  render(<NavLinks />);
  const toggle = screen.getByRole('button', { name: 'Menu' });
  fireEvent.click(toggle);
  expect(screen.getByRole('link', { name: 'Shell', current: 'page' }).getAttribute('href')).toBe('/doctrine/shell');
  const demo = within(screen.getByRole('region', { name: 'Business demo' }));
  expect(demo.queryByRole('link', { name: 'Overview' })).toBeNull();
  fireEvent.click(demo.getByRole('button', { name: 'Business demo' }));
  expect(demo.getByRole('link', { name: 'Overview' }).getAttribute('href')).toBe('/dashboard');
  const home = screen.getByRole('link', { name: 'Workbench' });
  home.addEventListener('click', event => event.preventDefault(), { once: true });
  fireEvent.click(home);
  expect(toggle.getAttribute('aria-expanded')).toBe('false');
});

it('keeps the Doctrine reading tied to the selected contact and measurement', async () => {
  render(<WorkbenchView model={workbench} />);
  fireEvent.click(screen.getByRole('button', { name: 'Select Bea' }));
  fireEvent.click(screen.getByRole('button', { name: 'PageRank' }));
  const panel = screen.getByRole('dialog', { hidden: true }) as HTMLDialogElement;
  panel.showModal = () => { panel.open = true; };
  panel.close = () => { panel.open = false; };
  fireEvent.click(screen.getByRole('button', { name: 'Doctrine' }));
  expect(panel.open).toBe(true);
  expect(panel.textContent).toContain('Bea · PageRank');
  expect(panel.textContent).toContain('1.5611');
  const lesson = within(panel).getByRole('link', { name: /Read Exemplar 034/ });
  expect(lesson.getAttribute('target')).toBe('_blank');
  const href = screen.getByRole('link', { name: 'Agent context' }).getAttribute('href')!;
  const { doctrine } = await GET(new Request(new URL(href, 'http://localhost'))).json();
  expect(lesson.getAttribute('href')).toBe(doctrine.related);
  expect(panel.textContent).toContain(doctrine.principle);
  fireEvent.click(screen.getByRole('button', { name: 'Close Doctrine' }));
  expect(screen.getByRole('button', { name: 'Bea 1.5611' }).getAttribute('aria-pressed')).toBe('true');
});

it('links the judgment on each recorded job to the corresponding Form and Agent evidence', async () => {
  render(<WorkbenchView model={workbench} />);
  const study = within(screen.getByRole('region', { name: 'Form evaluation study' }));
  for (const [key, name] of [['published', 'Named graph'], ['ephemeral', 'In memory']] as const) {
    fireEvent.click(study.getByRole('button', { name }));
    const href = study.getByRole('link', { name: 'Agent evidence' }).getAttribute('href')!;
    const { context } = await formFacts(new Request(new URL(href, 'http://localhost'))).json();
    const form = context.facts[0].value;
    expect(study.getByRole('link', { name: 'Inspect this Form' }).getAttribute('href')).toBe('/forms?run=' + key);
    expect(workbench.study[key].job).toEqual(form.task_job_receipt);
    expect(workbench.study[key].judgment).toEqual(form.run_report.returnJudgment);
    expect(study.getByText('Job succeeded')).toBeTruthy();
    expect(study.getByText(key === 'published' ? 'Return contract failed' : 'Return accepted')).toBeTruthy();
    expect(!!study.queryByText(/dataset_artifact/)).toBe(key === 'published');
  }
});
