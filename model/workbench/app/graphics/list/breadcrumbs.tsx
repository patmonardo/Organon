import { lusitana } from '@/graphics/font/lusitana';
import { BreadcrumbsRenderer, type BreadcrumbsProps } from '../../../../src/ui/components/list/breadcrumbs';

export default function Breadcrumbs({ breadcrumbs }: Pick<BreadcrumbsProps, 'breadcrumbs'>) {
  return <BreadcrumbsRenderer breadcrumbs={breadcrumbs} className={lusitana.className} />;
}
