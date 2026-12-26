import type { Idea } from '../../src/sdsl/idea';

export const catalog = {
  kind: 'specialized',
  section: 'System',
  id: 'catalog',
  controller: 'CatalogController',
  name: 'Catalog',
  route: '/catalog',
  components: [
    { id: 'grammar', name: 'Pinakes grammar' },
    { id: 'logic', name: 'Logic Machine' },
  ],
} satisfies Idea['components'][number];
