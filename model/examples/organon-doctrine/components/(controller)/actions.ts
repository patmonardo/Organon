'use server';

import { redirect } from 'next/navigation';
import { ProposalSchema } from '@data/schema/doctrine';
import { saveRecord } from '@controller/record';
import type { RecordDraft } from '@graphics/form/record';

export async function review(_: RecordDraft, form: FormData) {
  const draft = await saveRecord(form, ProposalSchema, async ({ provides }) => {
    redirect('/?provides=' + encodeURIComponent(provides));
  });
  return draft ?? { values: {} };
}

export async function reset() { redirect('/'); }
