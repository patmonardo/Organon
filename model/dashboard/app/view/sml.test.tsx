// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { runSml } from '@controller/sml';
import { runGql } from '@controller/gql';
import { exercise, featureGraph, lesson, study } from '@model/feature-study';
import { gqlLesson } from '@model/gql-lesson';
import { SmlReceiptSchema } from '@organon/model/sdsl/analytics-sml';
import { FeatureInvestigation } from './feature-study';
import { GqlBrowser } from './gql';

vi.mock('@controller/gql', () => ({ runGql: vi.fn() }));
vi.mock('@controller/sml', () => ({ runSml: vi.fn() }));
afterEach(() => { cleanup(); vi.resetAllMocks(); });

it('keeps the live comparison separate and discards the receipt when the mark changes', async () => {
  const preview = structuredClone(gqlLesson.preview);
  preview.task!.gdsl.components![0].component = 'analytics.sml';
  const recorded = study.cases.find(c => c.conflict === 'double')!;
  const stage = SmlReceiptSchema.parse({
    analysis: 'metaframe.sml.stage', artifactIds: ['metaframe.sml.stage'], input: null,
    frame: 'MetaFrame', rowCount: 3, facts: { mode: 'Fit', admitted: 1, refused: 3 },
    result: { ...recorded, order: study.order, links: study.links, truncated: false },
  });
  stage.result.refusals[0].ground = 'Changed ground';
  vi.mocked(runSml).mockResolvedValueOnce({ result: { preview } })
    .mockResolvedValueOnce({ result: { preview, stage, jobId: 'fit' } });
  render(<FeatureInvestigation study={study} exercise={exercise} lesson={lesson} graphName={featureGraph.name} />);
  expect(runSml).not.toHaveBeenCalled();
  fireEvent.click(screen.getByText('Preview Model'));
  fireEvent.click(await screen.findByText('Run Model'));
  expect(await screen.findByText(/live result differs/)).toBeTruthy();
  expect(screen.getByText('Changed ground')).toBeTruthy();
  expect(screen.getByRole('table', { name: 'Recorded output' })).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: /^plus / }));
  expect(screen.queryByText('Changed ground')).toBeNull();
  expect(screen.getByText('Preview Model')).toBeTruthy();
  expect(runSml).toHaveBeenLastCalledWith({ conflict: 'double', action: 'evaluate' });
});

it('invalidates the preview when the meaning schema changes on the Doctrine graph', async () => {
  const preview = structuredClone(gqlLesson.preview);
  const plan = preview.task!.gdsl;
  plan.componentCount = 2;
  plan.components!.push({ ...plan.components![0], index: 1, component: 'analytics.sml', requires: [0] });
  vi.mocked(runGql).mockResolvedValue({ result: { preview } });
  render(<GqlBrowser lesson={gqlLesson} graphs={[]} featureGraph={featureGraph} features measure />);
  fireEvent.click(screen.getByText('Preview query'));
  expect(await screen.findByText('analytics.gql → analytics.sml')).toBeTruthy();
  expect(runGql).toHaveBeenCalledWith({
    query: 'MATCH (a)-[:PROVIDES]->(b) RETURN b.id', graph: { study: 'features' }, unit: 'both', action: 'preview',
  });
  fireEvent.change(screen.getByLabelText(/Model schema/), { target: { value: 'bytes' } });
  expect(screen.queryByText('Run query')).toBeNull();
  expect(screen.getByText('Preview query')).toBeTruthy();
});
