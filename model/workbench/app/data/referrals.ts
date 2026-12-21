// The index in this list is the node ID in both the CLI and the workbench.
export const names = ['Astra', 'Bea', 'Chen', 'Dara', 'Eli'];
export const links = [[0, 1], [1, 2], [2, 0], [3, 0], [4, 0]];
export const referrals = {
  nodes: names.map((_, id) => id),
  relationships: links.map(([source, target]) => ({ type: 'REFERS_TO', source, target })),
};
