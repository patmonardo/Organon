'use server';

import type { Analysis } from '../../../analytics';
import { AnalyticsController } from '@/controller/analytics';

export async function preview(input: Analysis) {
  return AnalyticsController.preview(input);
}

export async function query(input: Analysis) {
  return AnalyticsController.query(input);
}
