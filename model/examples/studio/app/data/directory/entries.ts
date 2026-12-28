import { applicationEntries } from '@sdk/sdsl/application-entries';
import { application } from '../../components';
import type { Registry } from './index';

export function directoryEntries(registry: Registry) {
  return applicationEntries(application, registry);
}

export type Entries = ReturnType<typeof directoryEntries>;

export function methodHref(id: string) {
  return '/catalog?method=' + encodeURIComponent(id);
}

export function entryHref(path: string) {
  return '/catalog?view=gql&entry=' + encodeURIComponent(path);
}

export function runtimeHref(method: string) {
  return '/runtime?method=' + encodeURIComponent(method);
}

export function appHostHref(method?: string) {
  return method ? '/runtime/host?method=' + encodeURIComponent(method) : '/runtime/host';
}
