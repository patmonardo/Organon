import { contactTrace } from '@controller/contact-trace';

export function GET(request: Request) {
  const ids = new URL(request.url).searchParams.getAll('fact');
  const trace = ids.length > 1 ? null : contactTrace(ids[0]);
  if (!trace) return Response.json({ error: 'Unknown Contact fact' }, { status: 404 });
  return Response.json(trace);
}
