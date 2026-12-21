'use client';

import { AlgorithmFields, makeStep } from './algorithm-fields';
import { AlgorithmRun, exampleAlgorithms, type CatalogProps, type EditorProps } from './algorithm-run';

function DirectEditor({ steps: [step], options, change, purposes, disabled }: EditorProps) {
  return <fieldset className="min-w-0 border-t pt-4" disabled={disabled}>
    <AlgorithmFields step={step} options={options} purpose={purposes?.[step.name]}
      update={next => change([next])} />
  </fieldset>;
}

export function AlgorithmsView(props: CatalogProps) {
  // A direct mutation would replace the graph in the user's catalog.
  const options = (props.catalog?.algorithms ?? exampleAlgorithms)
    .map(a => ({ ...a, modes: a.modes.filter(mode => mode !== 'mutate') }))
    .filter(a => a.modes.length);
  if (!options.length) return <main><h1>Algorithms</h1><p>No read-only algorithms are available.</p></main>;
  const first = options.find(a => a.name === 'pagerank') ?? options[0];
  return <AlgorithmRun {...props} application="algorithms" options={options}
    initialSteps={[makeStep(first)]} editor={DirectEditor} />;
}
