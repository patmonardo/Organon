import response from '../../../../../gds/fixtures/collections/form/form_pureform_shell_dispatch/02-form-response.json';
import { FormReflectionSchema } from '@organon/model/sdsl/form-reflection';

// Only the validated projection crosses the server / browser boundary.
export const exampleForm = FormReflectionSchema.parse(response);
