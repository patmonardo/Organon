import type { StudioApi } from '../../api.generated';
import type { Requirement } from './index';

export type Observation = Awaited<ReturnType<StudioApi['catalog']['read']>>;

// Studio and the CLI compare the same declarations without changing the observation.
export function compare(requirements: readonly Requirement[], catalog: Observation, without?: string) {
  if (catalog.source !== 'live' && catalog.source !== 'cli' && catalog.source !== 'saved') {
    throw new Error('No Catalog observation to compare (' + catalog.source + ').');
  }
  const listed = new Set(catalog.entries.flatMap(entry => entry.type === 'operation'
    ? entry.modes.map(mode => entry.name + '@' + mode) : []));
  if (without !== undefined && (!listed.has(without) || !requirements.some(r => r.capability === without))) {
    throw new Error('Choose a listed requirement to omit, for example pagerank@mutate.');
  }
  const calls = requirements.map(r => ({
    ...r, listed: listed.has(r.capability) && r.capability !== without,
  }));
  return { catalog, without, calls, missing: calls.filter(call => !call.listed) };
}
