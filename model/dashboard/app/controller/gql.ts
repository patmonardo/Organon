'use server';

import { headers } from 'next/headers';
import { ZodError } from 'zod';
import { GqlModel, type GqlRequest } from '@model/gql';
import { isWorkbenchHost } from '@model/graph-workbench';
import { gqlComponent, type GqlEvidence } from '@organon/model/sdsl/analytics-gql';

export async function runGql(request: GqlRequest): Promise<{ result: GqlEvidence } | { error: string }> {
  const h = await headers();
  const host = h.get('host');
  if (!isWorkbenchHost(host) || h.get('origin') !== 'http://' + host) {
    return { error: 'Use the local Dashboard to query a graph.' };
  }
  try {
    return { result: await new GqlModel().execute(request) };
  } catch (error) {
    if (error instanceof ZodError) return { error: 'Check the query and the Kernel version. Expected a GQL Form.' };
    if (error instanceof TypeError) return { error: 'Cannot reach the Application Server. Refresh the page.' };
    if (!(error instanceof Error)) return { error: 'Unable to query this graph.' };
    // The compiler wraps a field error in each enclosing Form stage.
    const field = error.message.split(`invalid ${gqlComponent} call: `).at(-1);
    return { error: field || error.message };
  }
}
