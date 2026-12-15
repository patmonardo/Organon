"use server";

import { InvoiceController } from "@controller/invoice";
import type { RecordDraft } from "@graphics/form/record";

export default async function createInvoice(_draft: RecordDraft, form: FormData) {
  return InvoiceController.save(null, form);
}
