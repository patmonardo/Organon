import { contextFromFactTrace } from '@organon/model/sdsl/fact-trace';
import { logicStudy } from '@model/logic-study';

export async function GET(request: Request, { params }: { params: Promise<{ component: string }> }) {
  const { component } = await params;
  const choices = new URL(request.url).searchParams.getAll('select');
  const study = logicStudy(component, choices.length > 1 ? choices : choices[0]);
  if (!study) return Response.json({ error: 'Unknown LogicFrame study or selection.' }, { status: 400 });

  const { exercise, lesson, fixture, evidence, selected } = study;
  const context = contextFromFactTrace([{
    kind: 'logicframe.' + exercise.component, payload: evidence,
    meta: { factStore: { store: 'Doctrine', op: 'index', ids: [exercise.example + '/' + selected] } },
  }], { schema: { id: 'doctrine.' + component, name: exercise.question } });
  return Response.json({ source: 'recording', fixture, exercise, principle: lesson.principle, selected, context });
}
