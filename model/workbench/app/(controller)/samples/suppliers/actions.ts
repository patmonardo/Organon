'use server';

import { redirect } from 'next/navigation';
import { revalidatePath } from 'next/cache';
import type { RecordDraft } from '@graphics/form/record';
import { suppliers } from '../../../../../examples/business-mvc/suppliers';

export async function save(id: string | null, _draft: RecordDraft, data: FormData) {
  const result = suppliers.controller.save(id, data);
  if (!result.ok) return result.draft;
  revalidatePath(suppliers.route, 'layout');
  redirect(suppliers.route + '/' + result.id);
}

export async function remove(id: string) {
  suppliers.controller.remove(id);
  revalidatePath(suppliers.route, 'layout');
  redirect(suppliers.route);
}

export async function cancel() {
  redirect(suppliers.route);
}
