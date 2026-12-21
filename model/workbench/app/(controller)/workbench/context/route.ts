import { contextFromFactTrace } from '@organon/model/sdsl/fact-trace';
import { workbench, workbenchDesign } from '@model/workbench';

export function GET(request: Request) {
  const params = new URL(request.url).searchParams;
  const id = params.get('contact') ?? '0';
  const measure = params.get('measure') ?? 'received';
  const contact = workbench.graph.contacts[Number(id)];
  if (!/^\d+$/.test(id) || !contact || (measure !== 'received' && measure !== 'score')) {
    return Response.json({ error: 'Unknown contact or measure.' }, { status: 400 });
  }
  const selection = { id: Number(id), name: contact.name, measure, value: contact[measure] };
  const context = contextFromFactTrace([
    { kind: 'workbench.referrals', payload: workbench.graph },
    { kind: 'workbench.catalog', payload: workbench.catalog },
  ], { schema: { id: 'dashboard.workbench', name: 'Organon Workbench' } });
  const { heading, introduction, related, lesson, exercise } = workbench.reading;
  const doctrine = { heading, introduction, related, principle: lesson?.principle, exercise };
  return Response.json({ source: 'recording', design: workbenchDesign, selection, context, doctrine });
}
