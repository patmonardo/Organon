'use server';

import { revalidatePath } from 'next/cache';
import { redirect } from 'next/navigation';
import type { RecordDraft } from '@graphics/form/record';
import { ContactController } from '@controller/contact';

export async function saveContact(id: string | null, _draft: RecordDraft, form: FormData) {
  const invalid = await ContactController.save(id, form);
  if (invalid) return invalid;
  revalidatePath('/contacts');
  redirect('/contacts');
}

export async function deleteContact(id: string) {
  await ContactController.remove(id);
  revalidatePath('/contacts');
  redirect('/contacts');
}

export async function cancelContact() {
  redirect('/contacts');
}
