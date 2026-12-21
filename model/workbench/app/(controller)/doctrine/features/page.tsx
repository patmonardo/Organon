import { exercise, lesson, study, featureGraph } from '@model/feature-study';
import { FeatureInvestigation } from '@view/feature-study';

export const metadata = { title: 'Feature dependencies · Doctrine · Organon Dashboard' };

export default function Features() {
  return <FeatureInvestigation graphName={process.env.ORGANON_APP_TOKEN ? featureGraph.name : undefined} exercise={exercise} study={study} lesson={lesson} />;
}
