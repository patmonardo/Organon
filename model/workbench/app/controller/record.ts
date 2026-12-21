import { z } from "zod";
import type { OperationResult } from "@data/schema/base";
import type { RecordDraft } from "@graphics/form/record";

// Read only declared inputs. Route-bound IDs and server-managed fields stay separate.
export async function saveRecord<S extends z.ZodObject>(
  form: FormData,
  schema: S,
  write: (data: z.output<S>) => Promise<OperationResult<unknown>>,
): Promise<RecordDraft | undefined> {
  const values = Object.fromEntries(Object.keys(schema.shape).map(key => {
    const value = form.get(key);
    return [key, typeof value === "string" ? value : ""];
  }));
  const parsed = schema.safeParse(values);
  if (!parsed.success) {
    const errors: Record<string, string[]> = {};
    for (const issue of parsed.error.issues) {
      (errors[String(issue.path[0] ?? "_form")] ??= []).push(issue.message);
    }
    return { values, errors };
  }
  const result = await write(parsed.data);
  if (result.status === "error") {
    return { values, errors: result.errors ?? { _form: [result.message] } };
  }
}
