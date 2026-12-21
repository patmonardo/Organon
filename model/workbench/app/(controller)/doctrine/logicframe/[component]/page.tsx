import { notFound } from 'next/navigation';
import { logicStudy } from '@model/logic-study';
import { LogicInvestigation } from '@view/logic-study';

export const metadata = { title: 'LogicFrame · Doctrine · Organon Dashboard' };

export default async function Study({ params, searchParams }: {
  params: Promise<{ component: string }>;
  searchParams: Promise<{ select?: string | string[] }>;
}) {
  const { component } = await params;
  const { select } = await searchParams;
  const study = logicStudy(component, select);
  if (!study) notFound();
  return <LogicInvestigation study={study} />;
}
