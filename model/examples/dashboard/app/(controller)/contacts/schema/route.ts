import { contact } from '@data/schema/contact';
import { recordContext } from '@organon/model/sdsl/record-context';

export function GET() {
  const { specification, shape } = contact;
  return Response.json({ specification, shape, context: recordContext(specification) });
}
