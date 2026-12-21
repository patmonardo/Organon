import { pageLink, type Link, type LinkShape } from '../../schema/link';
import { LinkRenderer as PageLink } from '../list/link';

export { pageLink };

export function LinkRenderer({ link }: { link: LinkShape | Link }) {
  if ('layout' in link && link.layout.disabled) {
    return <span aria-disabled="true">{link.layout.label}</span>;
  }
  return <PageLink link={pageLink(link)} />;
}
