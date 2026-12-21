import { headers } from 'next/headers';
import { formCatalog } from '@controller/form-catalog';
import { FormCatalogView } from '@view/form-catalog';

export const metadata = { title: 'Form Catalog · Organon Dashboard' };

export default async function Catalog({ searchParams }: { searchParams: Promise<{ group?: string; view?: string }> }) {
  const { group, view } = await searchParams;
  const host = (await headers()).get('host');
  return <FormCatalogView key={[view, group].join('/')} initialGroup={group} {...await formCatalog(host, view === 'saved')} />;
}
