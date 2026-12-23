import { application } from '../components';
import { DashboardView } from '../view/dashboard';

export class DashboardController {
  static display() {
    return new DashboardView(application.components).display();
  }
}
