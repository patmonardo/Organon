'use server';

import type { FitReceipt, Proposal } from '@data/schema/doctrine';
import { evaluate } from '@model/doctrine';

export type FitState = { receipt?: FitReceipt; error?: string };

export async function fit(provides: Proposal['provides']): Promise<FitState> {
  try {
    const { receipt } = await evaluate('fit', { provides });
    return { receipt };
  } catch (error) {
    console.error(error);
    return { error: 'The Kernel could not fit this proposal. Check the server log.' };
  }
}
