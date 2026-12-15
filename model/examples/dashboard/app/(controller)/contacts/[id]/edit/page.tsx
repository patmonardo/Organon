import { ContactController } from '@controller/contact';
import { ContactView } from '@view/contact';

export default async function EditContact({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  return <ContactView row={await ContactController.load(id)} />;
}
