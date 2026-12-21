import { generateApplication, installComponents } from '../src/generator/application/idea';
import { workbench } from './idea';

const [command, target] = process.argv.slice(2);
if (command === 'scaffold' && target) {
  console.log(generateApplication(workbench, target).join('\n'));
} else if (command === 'install' || command === 'check') {
  const changes = installComponents(workbench, process.cwd(), command === 'check');
  console.log(changes.join('\n') || 'Generated Workbench components are current.');
} else {
  throw new Error('Use scaffold <directory>, install or check');
}
