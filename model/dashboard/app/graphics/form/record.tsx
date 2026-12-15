'use client';

import { useActionState } from 'react';
import { ShapeToJSXAdapter } from '@graphics/adapter/jsx';
import type { FormShape } from '@graphics/schema/form';

export type RecordDraft = { values: Record<string, string>; errors?: Record<string, string[]> };

export type RecordActions = {
  saveAction: (state: RecordDraft, data: FormData) => Promise<RecordDraft>;
  cancelAction: () => Promise<void>;
};

export function RecordForm({ shape, values, saveAction, cancelAction }: RecordActions & {
  shape: FormShape;
  values: RecordDraft['values'];
}) {
  const [draft, submit, pending] = useActionState(saveAction, { values });
  return (
    <fieldset disabled={pending} aria-busy={pending} className="min-w-0">
      {ShapeToJSXAdapter.toJSX(
        { ...shape, state: { ...shape.state, errors: draft.errors } },
        draft.values,
        { submit, cancel: cancelAction },
      )}
    </fieldset>
  );
}
