import type { Idea } from '../../src/sdsl/idea';

export const shell = {
  kind: 'specialized',
  section: 'System',
  id: 'shell',
  name: 'Shell',
  route: '/shell',
} satisfies Idea['components'][number];
