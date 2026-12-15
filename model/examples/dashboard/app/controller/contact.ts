import { saveRecord } from './record';
import { notFound } from 'next/navigation';
import { contact } from '@data/schema/contact';
import { ContactModel } from '@model/contact';

export class ContactController {
  static list(query = '', page = '1') {
    const number = Number(page);
    const term = typeof query === 'string' ? query.trim() : '';
    return ContactModel.list(term, Number.isSafeInteger(number) && number > 0 ? number : 1);
  }

  static async load(id: string) {
    const row = await ContactModel.find(id);
    if (!row) notFound();
    return row;
  }

  static save(id: string | null, form: FormData) {
    return saveRecord(form, contact.values, data => ContactModel.save(id, data));
  }

  static async remove(id: string) {
    if (!(await ContactModel.remove(id)).count) notFound();
  }
}
