import { FormReflectionSchema } from '@organon/model/sdsl/form-reflection';

export async function openFormResponse(file: File) {
  if (file.size > 4 * 1024 * 1024) throw new Error('Choose a JSON file up to 4 MiB.');
  const text = await file.text();
  try {
    return FormReflectionSchema.parse(JSON.parse(text));
  } catch {
    throw new Error('Choose a form_eval.evaluate response containing the FormServer proof.');
  }
}
