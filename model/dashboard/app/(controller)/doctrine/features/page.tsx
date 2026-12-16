import { exercise, lesson, study } from '@model/feature-study';
import { FeatureInvestigation } from '@view/feature-study';

export const metadata = { title: 'Feature dependencies · Doctrine · Organon Dashboard' };

export default function Features() {
  return <FeatureInvestigation exercise={exercise} study={study} lesson={lesson} />;
}
