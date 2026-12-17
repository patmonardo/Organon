'use client';

import { useState } from 'react';
import Link from 'next/link';
import { contextFromFactTrace } from '@organon/model/sdsl/fact-trace';
import { featureForm, smlComponent, type SmlEvidence } from '@organon/model/sdsl/analytics-sml';
import { StageResult } from './stage-result';
import { runSml } from '@controller/sml';
import type { FeatureRun, FeatureStudy } from '@data/schema/feature-study';
import { IrInspector, type IrSection } from './ir-inspector';

// Remounted on a mark change so a late reply cannot describe another proposal.
export function FeatureCheck({ recorded, study, graphName }: {
  graphName: string; recorded: FeatureRun; study: FeatureStudy;
}) {
  const [response, setResponse] = useState<SmlEvidence>();
  const [pending, setPending] = useState(false);
  const [error, setError] = useState('');
  const { conflict, proposal } = recorded;
  const proposed = proposal.features.find(feature => feature.name === conflict);
  const action = response && !response.stage ? 'evaluate' : 'preview';
  const form = featureForm(graphName, proposal, response?.stage ? 'evaluate' : action);
  const stage = response?.stage;
  const sections: IrSection[] = [{ label: 'Form', description: 'The count Model and the proposed marks.', value: form }];
  if (response) sections.push({ label: 'AppFrame', description: 'One scheduled MetaFrame call.', value: response.preview });
  if (stage) sections.push({ label: 'Agent context', description: 'Live Feature decisions and returned columns.',
    value: contextFromFactTrace([{ kind: smlComponent, payload: { source: 'live', form, stage, jobId: response.jobId } }],
      { schema: { id: smlComponent, name: 'Feature judgments' } }) });
  async function run() {
    setPending(true);
    setError('');
    try {
      const reply = await runSml({ conflict, action });
      if ('error' in reply) { setResponse(undefined); setError(reply.error); }
      else setResponse(reply.result);
    } catch {
      setError('Lost contact with the Dashboard. Check Jobs before trying again.');
      setResponse(undefined);
    } finally { setPending(false); }
  }
  const agrees = stage && (['admitted', 'refusals', 'columns'] as const).every(field =>
    JSON.stringify(recorded[field]) === JSON.stringify(stage.result[field])) &&
    study.order.join() === stage.result.order.join() && JSON.stringify(study.links) === JSON.stringify(stage.result.links);
  return <section className="overflow-hidden rounded-xl border border-slate-200 text-sm">
    <div className="flex flex-wrap items-center justify-between gap-3 p-5">
      <div className="space-y-1">
        <h2 className="font-semibold">Check the recording in the live Kernel</h2>
        <p>{proposed ? <>Propose <code>{proposed.unit}</code> for <strong>{proposed.name}</strong>.</> : 'Use the original marks.'}
          {' '}The Plan reads the supplied values ({proposal.values.join(', ')}).</p>
        <Link className="text-blue-700 hover:underline" href="/doctrine/shell?component=analytics.sml">shell.analytics.sml</Link>
      </div>
      <button type="button" disabled={pending} onClick={run}
        className="rounded-lg bg-blue-700 px-4 py-2 font-semibold text-white hover:bg-blue-800 disabled:opacity-60">
        {pending ? 'Working…' : action === 'preview' ? 'Preview Model' : 'Run Model'}
      </button>
    </div>
    {error && <p className="px-5 pb-4 text-rose-800" role="alert">{error}</p>}
    {response && <p className="px-5 pb-4" role="status">
      {stage ? agrees ? 'The live dependencies, order, decisions, grounds and columns match the recording.'
        : 'The live result differs from the recording. Compare the evidence below.'
        : 'AppFrame ready · one MetaFrame step. Run the Model to compare results.'}
      {response.jobId && <Link href={{ pathname: '/jobs', query: { job: response.jobId } }} className="ml-2 text-blue-700">Inspect job →</Link>}
    </p>}
    {stage && <StageResult stage={stage} />}
    <div className="px-5 pb-5"><IrInspector title="Model IR" source="Workbench" sections={sections} /></div>
  </section>;
}
