import { application } from './components';
import { Dashboard } from './graphics/dashboard';

export const metadata = { title: 'Dashboard' };

export default function Home() {
  return <Dashboard plugins={application.components} />;
}
