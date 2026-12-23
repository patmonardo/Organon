import { DashboardController } from './controller/dashboard';

export const metadata = { title: 'Dashboard' };

export default function Home() {
  return DashboardController.display();
}
