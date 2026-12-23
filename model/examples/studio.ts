import { fileURLToPath } from 'node:url';
import { componentSources, generateApplication, installComponents } from '../src/generator/application/idea';
import { generateRuntime } from '../src/generator/application/runtime';
import { runtimeSources } from '../src/generator/template/runtime';
import { suppliers } from './studio/suppliers';
import { supplierDashboard } from './studio/supplier-dashboard';
import { formCatalog } from './studio/form-catalog';
import { shell } from './studio/shell';
import { generator } from './studio/generator';
import { operations } from './studio/plugin-api';
import { monitor } from './studio/monitor';
import { dataframe } from './studio/dataframe';
import { baseframe } from './studio/baseframe';
import { metaframe } from './studio/metaframe';
import { logicframe } from './studio/logicframe';
import { algorithms } from './studio/algorithms';
import { automation } from './studio/automation';
import { analytics } from './studio/analytics';
import { graphframe } from './studio/graphframe';

const studio = { id: 'studio', name: 'Studio', components: [] };
const installed = { ...studio, components: [monitor, generator, formCatalog, shell, dataframe, baseframe, metaframe, logicframe, graphframe, algorithms, analytics, automation, suppliers, supplierDashboard] };
const directory = fileURLToPath(new URL('./studio/', import.meta.url));

switch (process.argv[2] ?? 'scaffold') {
  case 'scaffold':
    console.log(generateApplication(studio, directory).join('\n'));
    break;
  case 'preview': {
    const files = process.argv[3] === 'plugins' ? componentSources(installed, { runtime: true, api: operations }) : runtimeSources();
    for (const [path, source] of Object.entries(files)) console.log(path, '\n' + source);
    break;
  }
  case 'runtime':
    console.log(generateRuntime(directory).join('\n') || 'Runtime is current.');
    break;
  case 'plugins':
  case 'check': {
    const check = process.argv[2] === 'check';
    const paths = installComponents(installed, directory, { runtime: true, api: operations, check });
    console.log(paths.join('\n') || 'Runtime and Plugins are current.');
    break;
  }
  default:
    throw new Error('Use scaffold, preview [plugins], runtime, plugins or check');
}
