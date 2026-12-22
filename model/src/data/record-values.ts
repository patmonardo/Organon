import { z } from 'zod';
import { recordValues, type RecordSpec } from '../sdsl/record-model';

export type Row = Record<string, string> & { id: string };

// Seed generation, local storage and repository writes use the same normalization.
// Identity belongs to a stored row and is never accepted as a draft Feature.
export function recordData(spec: RecordSpec) {
  const values = recordValues(spec);
  const unique = spec.features.filter(field => field.unique);
  const rows = z.array(z.strictObject({
    ...values.shape,
    id: z.string().regex(/^[a-zA-Z0-9_-]+$/).refine(id => id !== 'create'),
  }));

  function stored(input: unknown): Row[] {
    const data: Row[] = rows.parse(input);
    for (const key of ['id', ...unique.map(field => field.id)]) {
      const keys = data.map(row => row[key]).filter(Boolean);
      if (new Set(keys).size !== keys.length) throw new Error(`Duplicate ${key} in stored records`);
    }
    return data;
  }

  function validate(input: unknown) {
    const parsed = values.safeParse(input);
    if (parsed.success) return { ok: true, data: parsed.data } as const;
    const errors: Record<string, string[]> = {};
    for (const issue of parsed.error.issues) {
      (errors[String(issue.path[0] ?? '_form')] ??= []).push(issue.message);
    }
    return { ok: false, errors } as const;
  }

  function conflict(field?: string, message = 'A unique value is already in use.'): Record<string, string[]> {
    const feature = spec.features.find(f => f.id === field);
    return feature ? { [feature.id]: [`${feature.label} is already in use.`] } : { _form: [message] };
  }

  return { stored, validate, unique, conflict };
}
