import { randomUUID } from 'node:crypto';
import { applicationsBranch, describeApplication } from './entries';
import { DirectorySchema, kinds, type DirectoryNode } from './schema';

type Registration = ReturnType<typeof describeApplication> & { source: 'Startup module' | 'Submitted JSON' };
export type Directory = ReturnType<typeof createDirectory>;

// One validated snapshot supplies name resolution, Catalog listings and Registry bindings.
export function createDirectory(platform: DirectoryNode[], initial: readonly unknown[] = []) {
  function snapshot(registrations: Registration[]) {
    const nodes = DirectorySchema.parse([...platform, applicationsBranch, ...registrations.flatMap(r => r.nodes)]);
    const interfaces = new Map(nodes.filter(n => kinds[n.label].bindable).map(n => [n.id, n]));
    const records = registrations.map(({ declaration, source, nodes }) => ({
      id: declaration.id, name: declaration.name, source, nodes,
      bindings: declaration.requires.map(path => {
        const target = interfaces.get(path);
        if (!target || nodes.some(n => n.id === path)) {
          throw new Error(declaration.id + ' requires an external declaration at ' + path);
        }
        return target;
      }),
    }));
    return { registrations, nodes, records, revision: randomUUID() };
  }

  let current = snapshot(initial.map(input => ({ ...describeApplication(input), source: 'Startup module' })));
  return {
    get nodes() { return structuredClone(current.nodes); },
    get records() { return structuredClone(current.records); },
    get revision() { return current.revision; },
    register(input: unknown) {
      const entry = describeApplication(input);
      current = snapshot([...current.registrations, { ...entry, source: 'Submitted JSON' }]);
    },
    withdraw(id: string) {
      const next = current.registrations.filter(r => r.declaration.id !== id);
      if (next.length === current.registrations.length) throw new Error('Unknown registration.');
      current = snapshot(next);
    },
  };
}
