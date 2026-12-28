import { z } from 'zod';

// Local application and Collections declarations used by the name resolver.
export const DirectoryKind = z.enum([
  'Directory', 'Frame', 'Component', 'Operation', 'Application', 'Method', 'Plugin',
]);
export type DirectoryKind = z.infer<typeof DirectoryKind>;
export const kinds: Record<DirectoryKind, {
  meaning: string; parents: DirectoryKind[]; bindable?: boolean;
}> = {
  Directory: { meaning: 'A namespace in Pinakes, including the root.', parents: ['Directory'] },
  Frame: { meaning: 'A Frame in Logic’s Collections declarations.', parents: ['Directory'] },
  Component: { meaning: 'A component of a Frame or a local part of a generated Plugin.', parents: ['Frame', 'Plugin'] },
  Operation: { meaning: 'A DirectCollect request and result contract from Logic.', parents: ['Frame', 'Component'], bindable: true },
  Application: { meaning: 'A registered application declaration.', parents: ['Directory'] },
  Method: { meaning: 'An interface declared by a registered application.', parents: ['Application'], bindable: true },
  Plugin: { meaning: 'A navigation entry supplied by a generated application.', parents: ['Application'] },
};

export const keyLimit = 160;
const node = z.strictObject({
  id: z.string().min(1).max(256), key: z.string().min(1).max(keyLimit), label: DirectoryKind,
  name: z.string().min(1).max(256), parent: z.string().nullable(),
});
export type DirectoryNode = z.infer<typeof node>;

// The path is the identity. A short lookup key can have multiple candidates.
export const DirectorySchema = z.array(node).min(1).max(256).superRefine((entries, ctx) => {
  const paths = new Map(entries.map(e => [e.id, e]));
  if (paths.size !== entries.length) ctx.addIssue({ code: 'custom', message: 'Duplicate Directory path' });
  if (!paths.has('/')) ctx.addIssue({ code: 'custom', message: 'Missing Directory root' });
  entries.forEach(({ id, label, parent }, i) => {
    const fail = (message: string) => ctx.addIssue({ code: 'custom', path: [i], message: message + ' at ' + id });
    if (id === '/') {
      if (label !== 'Directory' || parent !== null) fail('Invalid root');
      return;
    }
    const split = id.lastIndexOf('/');
    const owner = parent && paths.get(parent);
    if (split < 0 || id.startsWith('//') || !/^[a-zA-Z][a-zA-Z0-9_-]*$/.test(id.slice(split + 1)) ||
        parent !== (id.slice(0, split) || '/') || !owner || !kinds[label].parents.includes(owner.label)) {
      fail('Invalid parent for ' + label);
    }
    if (label === 'Application' && parent !== '/applications') fail('Application outside /applications');
    if (label === 'Frame' && parent !== '/collections') fail('Frame outside /collections');
    if (label === 'Operation' && !id.startsWith('/collections/')) fail('Operation outside /collections');
  });
});
