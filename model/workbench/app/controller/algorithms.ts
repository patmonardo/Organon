'use server';

import { headers } from 'next/headers';
import { ZodError } from 'zod';
import { AlgorithmModel, isWorkbenchHost } from '@model/algorithms';
import type { WorkRequest, WorkResult } from '@data/schema/algorithms';

export async function runAlgorithm(request: WorkRequest): Promise<{ result: WorkResult } | { error: string }> {
  const h = await headers();
  const host = h.get('host');
  if (!isWorkbenchHost(host) || h.get('origin') !== 'http://' + host) {
    return { error: 'Use the local Dashboard to run algorithms.' };
  }
  try {
    return { result: await new AlgorithmModel().execute(request) };
  } catch (error) {
    if (error instanceof ZodError) return { error: 'Invalid workbench request or unexpected Kernel response.' };
    if (error instanceof TypeError) return { error: 'Cannot reach the Application Server. Check its port and refresh.' };
    return { error: error instanceof Error ? error.message : 'Unable to run the request.' };
  }
}
