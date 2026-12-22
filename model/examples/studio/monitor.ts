import type { Idea } from '../../src/sdsl/idea';

export const monitor = {
  kind: 'specialized',
  section: 'System',
  id: 'monitor',
  name: 'Logic Monitor',
  route: '/monitor',
} satisfies Idea['components'][number];
