import { headers } from 'next/headers';
import { GqlModel } from '@model/gql';
import { isWorkbenchHost } from '@model/graph-workbench';
import { featureGraph } from '@model/feature-study';
import { gqlLesson } from '@model/gql-lesson';
import { GqlBrowser } from '@view/gql';

export const metadata = { title: 'Analytics GQL · Organon Dashboard' };

export default async function GqlPage({ searchParams }: { searchParams: Promise<{ model?: string; study?: string }> }) {
  const { model, study } = await searchParams;
  const host = (await headers()).get('host');
  if (!isWorkbenchHost(host) || !process.env.ORGANON_APP_TOKEN) return <GqlBrowser lesson={gqlLesson} />;
  let graphs;
  try {
    graphs = await new GqlModel().graphs();
  } catch {
    return <GqlBrowser lesson={gqlLesson} unavailable />;
  }
  return <GqlBrowser lesson={gqlLesson} graphs={graphs} featureGraph={featureGraph}
    key={study + '/' + model} features={study === 'features'} measure={model === 'measure'} />;
}
