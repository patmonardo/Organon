'use client';

import { useState } from 'react';
import type { runExperiment } from '@controller/nlp';
import type { Analysis } from '@data/schema/nlp';
import { nlpForm, sample } from '@graphics/form/nlp';
import { RecordForm, type RecordActions } from '@graphics/form/record';
import { Evidence } from '@graphics/evidence';

export function NlpView({ initial, analyzeAction }: {
  initial: Analysis;
  analyzeAction: typeof runExperiment;
}) {
  const [result, setResult] = useState(initial);
  const [revision, reset] = useState(0);
  const submit: RecordActions['saveAction'] = async (_, form) => {
    const { draft, analysis } = await analyzeAction(form);
    if (analysis) setResult(analysis);
    return draft;
  };
  return <div className="study-workspace">
    <div className="study-tools">
      <RecordForm key={revision} shape={nlpForm} values={sample} saveAction={submit}
        cancelAction={async () => { setResult(initial); reset(n => n + 1); }} />
      <section className="feature-rule">
        <p className="label">Feature</p>
        <h2 className="font-mono">{result.specification.feature}</h2>
        <p className="mt-2 text-sm">{result.specification.rule}</p>
        <p className="mt-3 text-sm">{result.tokenizer === 'WordPunct' ? 'WordPunct separates punctuation.' : 'Whitespace keeps punctuation attached.'} Blank lines are skipped.</p>
        <details><summary>Installed design · GDSL</summary><pre>{result.design}</pre></details>
      </section>
    </div>
    <Evidence key={revision} result={result} />
  </div>;
}
