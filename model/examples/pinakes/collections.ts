import { GdsCollectionsOperations, GdsComponentOperations } from '@organon/logic';
import { root } from './entries';
import type { DirectoryKind, DirectoryNode } from './schema';

type Operation = typeof GdsCollectionsOperations[keyof typeof GdsCollectionsOperations]
  | typeof GdsComponentOperations[number]['methods'][number][1];
type Contract = { path: string; key: string; inputs: string[]; outputs: string[] };

// Follow the Agent API for paths. The wire operation remains the lookup key.
export function directoryOfCollections() {
  const nodes: DirectoryNode[] = [
    { id: root.path, key: root.id, name: root.name, label: root.label, parent: root.parent },
    { id: '/collections', key: 'collections', name: 'Collections', label: 'Directory', parent: root.path },
  ];
  function add(parent: string, segment: string, label: DirectoryKind, key = segment) {
    const id = parent + '/' + segment;
    const name = label === 'Operation' ? segment.replace(/([a-z])([A-Z])/g, '$1 $2')
      : segment[0].toUpperCase() + segment.slice(1).replace(/frame$/, 'Frame');
    nodes.push({ id, key, name, label, parent });
    return id;
  }
  const contracts = new Map<string, Contract>();
  function declare(parent: string, method: string, { call, result }: Operation) {
    const key = call.shape.op.value;
    if (contracts.has(key)) throw new Error('Duplicate Collections operation ' + key);
    const path = add(parent, method, 'Operation', key);
    contracts.set(key, { key, path,
      inputs: Object.keys(call.shape.program.shape), outputs: Object.keys(result.shape) });
  }
  for (const [frame, operation] of Object.entries(GdsCollectionsOperations)) {
    const owner = add('/collections', frame, 'Frame');
    declare(owner, 'collect', operation);
    for (const component of GdsComponentOperations) {
      if (component.frame !== frame) continue;
      const part = add(owner, component.name, 'Component');
      for (const [method, operation] of component.methods) {
        declare(part, method, operation);
      }
    }
  }
  if (new Set(nodes.map(node => node.id)).size !== nodes.length) throw new Error('Duplicate Directory path');
  return { nodes, contracts };
}

// One short document per operation. Keep the original Directory paths and parents.
export function interfaceCorpus({ nodes, contracts }: ReturnType<typeof directoryOfCollections>) {
  return { nodes: nodes.map(node => {
    const c = node.label === 'Operation' && contracts.get(node.key);
    return c ? { ...node, name: `${c.key} ( ${c.inputs.join(' ')} ) → ${c.outputs.join(' ')}` } : node;
  }) };
}
