import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { headers } from 'next/headers';
import { RecognitionStudy } from '@organon/model/sdsl/recognition';
import { isWorkbenchHost } from '@model/graph-workbench';
import { ExperimentWorkbench } from '@view/experiment';

export const metadata = { title: 'Experimental design · Doctrine' };

export default async function Experiments() {
  const enabled = !!process.env.ORGANON_APP_TOKEN && isWorkbenchHost((await headers()).get('host'));
  const path = join(process.cwd(), '../../gds/Doctrine/DATASET/recognition.json');
  const initial = RecognitionStudy.parse(JSON.parse(readFileSync(path, 'utf8')));
  return <ExperimentWorkbench initial={initial} enabled={enabled} />;
}
