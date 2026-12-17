'use server';

import { GqlModel, type GqlRequest } from '@model/gql';
import { localAnalysis } from './analytics';

export async function runGql(request: GqlRequest) {
  return localAnalysis(() => new GqlModel().execute(request));
}
