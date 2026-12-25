import { GdsCollectionsOperations as frames, GdsLanguageOperations as language, GdsCorpusOperations as corpus, type KernelRun } from '@organon/logic';
import { notation } from '@sdk/sdsl/baseframe';
import { runtimeContract } from './runtime-contract';

// Inspect only the selected exchange. Wire completion precedes the Agent's
// independent verification, so report observations without claiming a verdict.
export function observeCall(run: KernelRun) {
  const contract = runtimeContract(run.request.model.id);
  if (!contract) return;
  const output = run.status === 'returned' ? run.result.output : undefined;
  const facts: [string, string][] = [];
  let gql: string | undefined;
  if (contract.methods.includes('logicframe.wordIndex')) {
    const input = corpus.wordIndex.call.safeParse(run.request.input);
    const result = corpus.wordIndex.result.safeParse(output);
    if (input.success) facts.push(['Documents', String(input.data.program.documents.length)]);
    if (result.success) facts.push(['Distinct words', String(result.data.terms.length)]);
  } else if (contract.topic === 'logicframe') {
    const split = language.tokenize.call.safeParse(run.request.input);
    const parse = language.parse.call.safeParse(run.request.input);
    if (split.success) {
      const result = language.tokenize.result.safeParse(output);
      if (result.success) facts.push(['Returned tokens', String(result.data.tokens.length)]);
    } else if (parse.success) {
      facts.push(['Input tokens', parse.data.program.tokens.join(' · ')]);
      const result = language.parse.result.safeParse(output);
      if (result.success) facts.push(['Complete readings', String(result.data.readings.length)]);
    }
  } else if (contract.topic === 'baseframe') {
    const input = frames.baseframe.call.safeParse(run.request.input);
    if (input.success) {
      const { program } = input.data;
      gql = notation(program);
      facts.push(['Graph', program.nodes[0].values.length + ' Nodes · ' + (program.links[0]?.values.length ?? 0) + ' Links']);
      const result = frames.baseframe.result.safeParse(output);
      if (result.success) {
        const { table, bindings } = result.data;
        const paths = bindings.reduce((n, b) => n + (Array.isArray(b) ? b.length : 1), 0);
        facts.push(['Returned rows', String(table.rows.length)], ['Contributing paths', String(paths)]);
      }
    }
  } else if (contract.topic === 'metaframe') {
    const input = frames.metaframe.call.safeParse(run.request.input);
    if (input.success) {
      const { model, features, plan } = input.data.program;
      facts.push(['Model', model.id], ['Proposed', features.map(f => f.name).join(', ')],
        ['Plan', (plan.select_where ? 'Keep ' + plan.select_where + ' → ' : '') + plan.project.join(', ')]);
      const result = frames.metaframe.result.safeParse(output);
      if (result.success) {
        const { admitted, refused, table } = result.data;
        facts.push(['Admitted', admitted.join(', ') || 'None'], ['Refused', refused.map(r => r.feature + ' · ' + r.reason).join(', ') || 'None'],
          ['Returned rows', String(table.rows.length)]);
      }
    }
  }
  return { methods: contract.methods, facts, gql };
}
