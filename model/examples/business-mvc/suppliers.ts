import { homedir } from 'node:os';
import { join } from 'node:path';
import { scaffoldRecord } from '../../src/generator';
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

export const suppliers = scaffoldRecord({
  id: 'business.suppliers',
  title: 'Suppliers',
  classification: { genus: 'record', species: 'supplier' },
  models: [{ id: 'supplier', label: 'Supplier' }],
  features: [
    { modelId: 'supplier', id: 'name', label: 'Supplier name', kind: 'text', required: true, maxLength: 120 },
    { modelId: 'supplier', id: 'email', label: 'Order email', kind: 'email', required: true, unique: true, maxLength: 254 },
    { modelId: 'supplier', id: 'address', label: 'Address', kind: 'address', required: false, maxLength: 500 },
  ],
  plans: [
    { modelId: 'supplier', id: 'list', label: 'Suppliers', pageSize: 5, orderBy: { featureId: 'name', direction: 'asc' } },
    { modelId: 'supplier', id: 'search', label: 'Search', featureIds: ['name', 'email', 'address'] },
    { modelId: 'supplier', id: 'create', label: 'New supplier' },
    { modelId: 'supplier', id: 'edit', label: 'Edit' },
    { modelId: 'supplier', id: 'delete', label: 'Delete' },
  ],
}, '/samples/suppliers', store);
