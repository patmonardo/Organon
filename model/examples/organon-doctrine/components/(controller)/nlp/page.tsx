import { connection } from 'next/server';
import { runExperiment } from '@controller/nlp';
import { sample } from '@graphics/form/nlp';
import { StudyFigure } from '@graphics/study-figure';
import { analyze } from '@model/nlp';
import { NlpView } from '@view/nlp';
import '@graphics/style/study.css';

export const metadata = { title: 'NLP designer · Organon Doctrine' };

export default async function Page() {
  await connection();
  const initial = await analyze(sample);
  return <article className="study">
    <div className="study-heading">
      <div>
        <p className="label">LogicFrame study</p>
        <h1>NLP designer</h1>
        <p>How do token boundaries change what holds in a corpus?</p>
      </div>
      <StudyFigure />
    </div>
    <NlpView initial={initial} analyzeAction={runExperiment} />
  </article>;
}
