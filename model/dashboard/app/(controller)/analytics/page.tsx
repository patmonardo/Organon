import { analyticsGuides } from '@model/analytics';
import { notation, reading, studies } from '@model/baseframe';
import { AnalyticsView } from '@view/analytics';
import { BaseFrameView } from '@view/baseframe';

export const metadata = { title: 'Analytics · Organon Dashboard' };

export default function Analytics() {
  return <AnalyticsView guides={analyticsGuides}>
    <BaseFrameView studies={studies} notation={notation} reading={reading} />
  </AnalyticsView>;
}
