import { formContext } from '@organon/model/sdsl/form-reflection';
import { exampleForm } from '@model/forms';

export function GET() {
  return Response.json(formContext(exampleForm, 'example'));
}
