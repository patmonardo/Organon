import { algorithmCatalog } from '@controller/algorithm-catalog';
import { DoctrineDialog } from '@view/doctrine';
import { ReferralPlanStudy } from '@view/referral-study';
import { shellManual, referralPipeline } from '@model/shell-manual';
import { AutomationView } from '@view/automation';

export const metadata = { title: 'Automation · Organon Dashboard' };

export default async function Automation({ searchParams }: { searchParams: Promise<{ algorithm?: string }> }) {
  const { algorithm } = await searchParams;
  return <AutomationView key={algorithm} initialAlgorithm={algorithm} {...await algorithmCatalog()} initialPipeline={referralPipeline()}
    help={<DoctrineDialog><ReferralPlanStudy study={shellManual.referralStudy} panel /></DoctrineDialog>} />;
}
