import type { Idea } from '../../src/sdsl/idea';

export const catalog = {
  kind: 'specialized',
  section: 'System',
  id: 'catalog',
  controller: 'CatalogController',
  name: 'Catalog',
  route: '/catalog',
  components: [
    { id: 'grammar', name: 'Catalog grammar' },
    { id: 'logic', name: 'Logic' },
  ],
} satisfies Idea['components'][number];
