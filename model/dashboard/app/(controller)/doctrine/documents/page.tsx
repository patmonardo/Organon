import { chapters, documents, lesson } from '@model/document-study';
import { DocumentInvestigation } from '@view/document-study';

export const metadata = { title: 'Document judgments · Doctrine · Organon Dashboard' };

export default function Documents() {
  return <DocumentInvestigation study={documents} chapters={chapters} lesson={lesson} />;
}
