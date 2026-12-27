import { supplierData } from './supplier-form';
import { RecordSpecSchema } from '../../src/sdsl/record-model';
import type { Idea } from '../../src/sdsl/idea';

// One Plugin declaration. The Generator writes the MVC modules and the Next route.
export const suppliers = {
  kind: 'record',
  id: 'suppliers',
  controller: 'SupplierController',
  route: '/suppliers',
  components: [{ id: 'dashboard', name: 'Supplier dashboard' }],
  record: RecordSpecSchema.parse(supplierData.declaration),
  view: { primary: 'name', columns: 'single' },
  store: {
    provider: 'prisma',
    initial: [
      { id: 'alder', name: 'Alder Paper Co.', email: 'orders@alder.example', address: 'Portland, OR' },
      { id: 'birch', name: 'Birch Bindery', email: 'hello@birch.example', address: 'Salem, OR' },
      { id: 'cedar', name: 'Cedar Print', email: 'print@cedar.example', address: 'Seattle, WA' },
      { id: 'delta', name: 'Delta Office Supply', email: 'sales@delta.example', address: 'Tacoma, WA' },
      { id: 'elm', name: 'Elm Stationery', email: 'orders@elm.example', address: 'Eugene, OR' },
      { id: 'fir', name: 'Fir Packaging', email: 'orders@fir.example', address: 'Bend, OR' },
    ],
  },
} satisfies Idea['components'][number];
