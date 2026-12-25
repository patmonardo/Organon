import { Modules } from '../../graphics/runtime/modules';
import { runtimeModules } from '../../runtime';

export const metadata = { title: 'Runtime' };

export default function RuntimePage() {
  return <Modules runtime={runtimeModules} />;
}
