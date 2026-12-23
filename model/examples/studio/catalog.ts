import type { Idea } from '../../src/sdsl/idea';

export const catalog = {
  kind: 'specialized',
  section: 'System',
  id: 'catalog',
  controller: 'CatalogController',
  name: 'Catalog',
  route: '/catalog',
} satisfies Idea['components'][number];
