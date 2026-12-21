import type { Idea } from '../src/sdsl/idea';

export const workbench = {
  id: 'workbench',
  name: 'Organon Workbench',
  components: [{
    kind: 'record',
    id: 'suppliers',
    route: '/samples/suppliers',
    view: { primary: 'name', columns: 'single' },
    record: {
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
    },
    store: {
      directory: 'business-mvc',
      initial: [
        { id: 'alder', name: 'Alder Paper Co.', email: 'orders@alder.example', address: 'Portland, OR' },
        { id: 'bay', name: 'Bay Bindery', email: 'desk@bay.example', address: 'Oakland, CA' },
        { id: 'cedar', name: 'Cedar Press', email: 'print@cedar.example', address: 'Madison, WI' },
        { id: 'grove', name: 'Grove Office Supply', email: 'office@grove.example', address: 'Seattle, WA' },
        { id: 'juniper', name: 'Juniper Textiles', email: 'sales@juniper.example', address: 'Santa Fe, NM' },
        { id: 'linden', name: 'Linden Freight', email: 'dispatch@linden.example', address: 'Spokane, WA' },
        { id: 'north', name: 'North Coast Ink', email: 'ink@northcoast.example', address: 'Portland, OR' },
      ],
    },
  }, {
    kind: 'relation',
    id: 'relation-study',
    name: 'Relation Study',
    route: '/samples/graphics',
    title: 'Is this relation transitive?',
    description: 'Every two-step path must have a direct edge between its endpoints. Change the relation and check the paths below.',
    edges: [['A', 'B'], ['A', 'D'], ['B', 'C'], ['D', 'C']],
    candidate: ['A', 'C'],
    sections: ['Experiment', 'Figures', 'Rule', 'Witnesses'],
  }],
} satisfies Idea;
