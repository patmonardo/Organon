import { RuntimeController } from '../../controller/runtime';

export const metadata = { title: 'Runtime' };

export default function RuntimePage() {
  return RuntimeController.modules();
}
