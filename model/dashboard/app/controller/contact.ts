import { saveRecord } from './record';
import { notFound } from 'next/navigation';
import { requireRecordPlan, resolveRecordList } from '@organon/model/sdsl/record-plan';
import { contact } from '@data/schema/contact';
import { ContactModel } from '@model/contact';

export class ContactController {
  static list(query = '', page = '1') {
    return ContactModel.list(resolveRecordList(contact.specification, query, page));
  }

  static async load(id: string) {
    const row = await ContactModel.find(id);
    if (!row) notFound();
    return row;
  }

  static save(id: string | null, form: FormData) {
    requireRecordPlan(contact.specification, id === null ? 'create' : 'edit');
    return saveRecord(form, contact.values, data => ContactModel.save(id, data));
  }

  static async remove(id: string) {
    requireRecordPlan(contact.specification, 'delete');
    if (!(await ContactModel.remove(id)).count) notFound();
  }
}
