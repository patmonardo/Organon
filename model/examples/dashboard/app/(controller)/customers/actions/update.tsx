"use server";

import { CustomerController } from "@controller/customer";
import type { RecordDraft } from "@graphics/form/record";

export default async function updateCustomer(id: string, _draft: RecordDraft, form: FormData) {
  return CustomerController.save(id, form);
}
