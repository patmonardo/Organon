import { ApplicationHost } from '@sdk/execution/application-host';
import { pinakes } from '../../../pinakes';
import { studioDataset } from '../data/pinakes/dataset';

function install() {
  const host = new ApplicationHost();
  const directory = host.register(pinakes(studioDataset));
  return { host, directory };
}

// Server pages and actions can be bundled separately. One registration per
// Studio process, shared only for the installed, public Studio declarations.
const processState = globalThis as typeof globalThis & { organonApplications?: ReturnType<typeof install> };
export const applications = processState.organonApplications ??= install();
