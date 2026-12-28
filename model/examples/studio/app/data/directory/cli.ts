import { parseArgs } from 'node:util';
import { loadDirectory, saveDirectory } from '../../server/directory';
import { studioApi } from '../../server/plugin-api';
import { catalogCoverage, registry } from './index';
import { methods } from './methods';
import { coverageStudy, registrationStudy } from './baseframe';

async function main() {
  const { values } = parseArgs({ options: {
    dataset: { type: 'boolean' }, save: { type: 'boolean' },
    registry: { type: 'boolean' }, without: { type: 'string' },
    script: { type: 'boolean' }, check: { type: 'boolean' },
  } });
  if (values.save && !values.dataset) throw new Error('Use --save with --dataset.');
  if (values.dataset) {
    if (values.registry || values.script || values.check || values.without !== undefined) throw new Error('Use --dataset separately.');
    const result = await (values.save ? saveDirectory() : loadDirectory());
    console.log(result.dataset, result.nodes, 'names ·', result.rows.length, 'bindings ·', result.sentence, result.all);
    console.log('Artifacts', result.artifacts.join(', '));
    if ('path' in result) console.log('Verified', result.path + '/.frame', 'stage', result.saved);
    for (const row of result.rows.filter(r => !r.agrees)) console.log(row.id, row.declared, row.resolved);
    if (!result.all) process.exitCode = 1;
    return;
  }
  if (values.registry && values.without !== undefined) throw new Error('Use --without on the coverage study.');
  if (values.script && values.check) throw new Error('Use --script or --check separately.');

  const directory = values.registry ? undefined : catalogCoverage(await studioApi({ host: 'localhost' }).catalog.read({}), values.without);
  const study = directory ? coverageStudy(directory) : registrationStudy(registry);
  if (values.script) return console.log(study.script);

  console.log('Organon Directory');
  console.log(registry.length + ' installed Plugins · ' + registry.flatMap(p => p.methods).length + ' registered methods');
  if (directory) {
    const { calls, missing, catalog, without } = directory;
    console.log('Kernel · ' + catalog.source + ' · ' + catalog.entries.filter(row => row.type === 'operation').length + ' operations' + (without ? ' · simulation without ' + without : ''));
    for (const row of calls) {
      console.log((row.listed ? '  listed  ' : '  MISSING ') + row.kind.padEnd(10) + row.name.padEnd(30) + row.capability);
    }
    console.log((calls.length - missing.length) + '/' + calls.length + ' requirements listed. No workflows executed.');
  } else {
    for (const plugin of registry) {
      console.log('\n' + plugin.name + ' · ' + plugin.href);
      for (const method of methods.filter(m => m.plugin === plugin.id)) {
        const targets = method.contracts.map(c => c.api + ' · ' + c.model);
        console.log('  ' + method.id.padEnd(36) + (targets.join(', ') || method.source));
      }
    }
  }
  if (values.check) {
    console.log('\n' + study.gql);
    const reply = await studioApi({ host: 'localhost' }).baseframe.collect(study.program);
    if (!reply.ok) throw reply.error;
    study.verify(reply.output.table.rows);
    console.log(reply.source.port + ' · ' + reply.output.table.rows.length + ' paths agree with the TypeScript result.');
  }
}

main().catch(error => {
  console.error(error instanceof Error ? error.message : error);
  process.exitCode = 1;
});
