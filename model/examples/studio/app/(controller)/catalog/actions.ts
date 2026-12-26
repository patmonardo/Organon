'use server';

import { CatalogController } from '@/controller/catalog';

export async function checkName(text: string) {
  return CatalogController.checkName(text);
}
