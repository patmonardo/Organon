"use server";

import { CustomerController } from "@controller/customer";
import type { RecordDraft } from "@graphics/form/record";

export default async function createCustomer(_draft: RecordDraft, form: FormData) {
  return CustomerController.save(null, form);
}
