import { contextFromFactTrace } from '@organon/model/sdsl/fact-trace';
import { shellManual } from '@model/shell-manual';

export function GET() {
  const { components, guides } = shellManual;
  const context = contextFromFactTrace(components.map(component => ({
    kind: 'doctrine.ShellComponent',
    payload: { ...component, guides: guides.filter(g => g.calls.some(call => call.name === component.name)).map(g => g.id) },
    meta: { factStore: { store: 'Doctrine', op: 'index', ids: [component.name] } },
  })), { schema: { id: 'doctrine.shell', name: 'Shell Components' }, maxFacts: components.length });
  return Response.json({ context, guides, referralStudy: shellManual.referralStudy, source: 'Recorded Shell registry' });
}
