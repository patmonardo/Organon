import { ModelFormDB } from '../../src/sdsl/formdb';
import declaration from './suppliers.sdsl.json';
import example from '../../../logic/examples/formdb.json';
import { modelDataFor } from '../../src/sdsl/record-model';

// The Generator and FormDB inspector resolve the same SDSL. The Plugin
// keeps its route, presentation, provider and initial rows in suppliers.ts.
const db = new ModelFormDB({
  ...example,
  sdsl: [declaration],
  givenForms: example.givenForms.map(g => g.id === 'supplier.contact' ? { ...g, sdsl: declaration.id } : g),
});
const contact = db.givenForm('supplier.contact');
const data = modelDataFor(contact?.sdsl);
if (!contact?.sdsl || !data) throw new Error('Supplier contact requires a Model Data declaration.');
export const supplierForm = contact;
export const supplierSpecies = contact.sdsl;
export const supplierData = data;
export const supplierRepository = db;
