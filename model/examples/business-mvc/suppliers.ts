import { homedir } from 'node:os';
import { join } from 'node:path';
import { generateApplication } from '../../src/generator/application/idea';
import { supplierIdea } from './idea';
import { jsonStore } from './json-store';

const root = process.env.XDG_DATA_HOME || join(homedir(), '.local', 'share');
const store = jsonStore(join(root, 'organon', 'business-mvc', 'suppliers.json'), [
  { id: 'alder', name: 'Alder Paper Co.', email: 'orders@alder.example', address: 'Portland, OR' },
  { id: 'bay', name: 'Bay Bindery', email: 'desk@bay.example', address: 'Oakland, CA' },
  { id: 'cedar', name: 'Cedar Press', email: 'print@cedar.example', address: 'Madison, WI' },
  { id: 'grove', name: 'Grove Office Supply', email: 'office@grove.example', address: 'Seattle, WA' },
  { id: 'juniper', name: 'Juniper Textiles', email: 'sales@juniper.example', address: 'Santa Fe, NM' },
  { id: 'linden', name: 'Linden Freight', email: 'dispatch@linden.example', address: 'Spokane, WA' },
  { id: 'north', name: 'North Coast Ink', email: 'ink@northcoast.example', address: 'Portland, OR' },
]);

export const business = generateApplication(supplierIdea, { 'business.suppliers': store });
export const suppliers = business.form('business.suppliers');
