import type { Analysis } from '../../analytics';
import type { PluginRequest } from '@sdk/sdsl/idea';
import { AnalyticsView } from '@/view/analytics';
import { withApi } from '@/server/with-api';
import { preview, query } from '@/(controller)/analytics/actions';

export class AnalyticsController {
  static display(_request: PluginRequest) {
    const view = new AnalyticsView({ preview, query });
    return view.display();
  }

  static preview(input: Analysis) {
    return withApi(api => api.analytics.preview(input));
  }

  static query(input: Analysis) {
    return withApi(api => api.analytics.query(input));
  }
}
