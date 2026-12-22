import type { Idea } from '../../src/sdsl/idea';

export const generator = {
  kind: 'specialized',
  section: 'System',
  id: 'generator',
  name: 'Generator',
  route: '/generator',
} satisfies Idea['components'][number];
