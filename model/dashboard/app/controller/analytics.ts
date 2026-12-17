import { headers } from 'next/headers';
import { ZodError } from 'zod';
import { isWorkbenchHost } from '@model/graph-workbench';

export async function localAnalysis<T>(run: () => Promise<T>): Promise<{ result: T } | { error: string }> {
  const h = await headers();
  const host = h.get('host');
  if (!isWorkbenchHost(host) || h.get('origin') !== 'http://' + host) {
    return { error: 'Use the local Dashboard to run Shell Analytics.' };
  }
  try {
    return { result: await run() };
  } catch (error) {
    if (error instanceof ZodError) return { error: 'Check the Model, query and Kernel version. Expected a Shell Analytics Form.' };
    if (error instanceof TypeError) return { error: 'Cannot reach the Application Server. Refresh the page.' };
    if (!(error instanceof Error)) return { error: 'Unable to run the analysis.' };
    return { error: error.message.split(/invalid analytics\.(?:gql|sml) call: /).at(-1) || error.message };
  }
}
