"use server";

import { InvoiceController } from "@controller/invoice";
import type { RecordDraft } from "@graphics/form/record";

export default async function updateInvoice(id: string, _draft: RecordDraft, form: FormData) {
  return InvoiceController.save(id, form);
}
