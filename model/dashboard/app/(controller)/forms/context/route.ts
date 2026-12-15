import { formContext } from '@organon/model/sdsl/form-reflection';
import { contactReferrals, exampleForm } from '@model/forms';
import { referralContext } from '@controller/forms';

export function GET(request: Request) {
  const run = new URL(request.url).searchParams.get('run');
  if (run === 'ephemeral' || run === 'published') {
    return Response.json(referralContext(contactReferrals[run]));
  }
  if (run !== null) return Response.json({ error: 'Unknown recorded run' }, { status: 400 });
  return Response.json(formContext(exampleForm, 'example'));
}
