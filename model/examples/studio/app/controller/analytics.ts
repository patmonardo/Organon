import type { Analysis } from '../../analytics';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { AnalyticsView } from '@/view/analytics';
import { StudioController } from './studio';
import { preview, query } from '@/(controller)/analytics/actions';

export type AnalyticsModel = {
  preview: typeof preview;
  query: typeof query;
};

export class AnalyticsController extends StudioController {
  static display(_request: PluginRequest) {
    const view = new AnalyticsView({ preview, query });
    return view.display();
  }

  static preview(input: Analysis) {
    return this.withApi(api => api.analytics.preview(input));
  }

  static query(input: Analysis) {
    return this.withApi(api => api.analytics.query(input));
  }
}
