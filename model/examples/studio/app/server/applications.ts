import { ApplicationHost } from '@sdk/execution/application-host';
import { applicationDirectory } from '@sdk/execution/application-directory';
import { studioDataset } from '../data/directory/dataset';

function install() {
  const host = new ApplicationHost();
  const directory = host.register(applicationDirectory(studioDataset));
  return { host, directory };
}

// Server pages and actions can be bundled separately. One registration per
// Studio process, shared only for the installed, public Studio declarations.
const processState = globalThis as typeof globalThis & { organonApplications?: ReturnType<typeof install> };
export const applications = processState.organonApplications ??= install();
