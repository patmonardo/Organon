import { createElement } from 'react';
import type { application } from '../components';
import { Dashboard } from '../graphics/dashboard';

export class DashboardView {
  constructor(private readonly plugins: typeof application.components) {}

  display() {
    return createElement(Dashboard, { plugins: this.plugins });
  }
}
