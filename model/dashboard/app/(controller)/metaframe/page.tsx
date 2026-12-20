import { studies } from '@model/baseframe';
import { MetaFrameDesign } from '@view/metaframe-design';

export const metadata = { title: 'MetaFrame · Organon Dashboard' };

export default async function MetaFrame({ searchParams }: { searchParams: Promise<{ study?: string }> }) {
  const study = (await searchParams).study === 'surprisal' ? 'surprisal' : 'walks';
  return <MetaFrameDesign key={study} initial={study} walks={studies.walks.rows}
    estimates={studies.surprisal.rows} />;
}
