import { relationStudy } from '@model/relation-study';
import { relationView } from '@view/relation-study';

export const metadata = { title: 'Graphics · Transitivity' };

export default async function Page({ searchParams }: { searchParams: Promise<{ edge?: string }> }) {
  return relationView(relationStudy((await searchParams).edge === 'AC'));
}
