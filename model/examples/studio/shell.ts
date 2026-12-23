import type { Idea } from '../../src/sdsl/idea';

export const shell = {
  kind: 'specialized',
  section: 'System',
  id: 'shell',
  controller: 'ShellController',
  name: 'Shell',
  route: '/shell',
} satisfies Idea['components'][number];
