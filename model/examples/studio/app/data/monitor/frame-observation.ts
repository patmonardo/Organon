import {
  GdsCollectionsOperations as frames, GdsLanguageOperations as language,
  GdsCorpusOperations as corpus, type KernelRun,
} from '@organon/logic';
import { notation } from '@sdk/sdsl/baseframe';
import { requestContract } from '../directory/runtime-contract';

type Fact = [label: string, value: string];
export type FrameObservation = {
  methods: readonly string[];
  facts: readonly Fact[];
  gql?: string;
};

// A request can be inspected while held. A returned result still awaits the
// Agent's independent checks, so these facts describe the exchange only.
export function observeCall(run: KernelRun): FrameObservation | undefined {
  const contract = requestContract(run.request);
  if (!contract) return;
  const { methods, topic } = contract;
  const { input } = run.request;
  const output = run.status === 'returned' ? run.result.output : undefined;

  if (contract.op === corpus.wordIndex.call.shape.op.value) return { methods, facts: wordIndexFacts(input, output) };
  if (topic === 'logicframe') return { methods, facts: languageFacts(input, output) };
  if (topic === 'baseframe') return { methods, ...graphObservation(input, output) };
  if (topic === 'metaframe') return { methods, facts: featureFacts(input, output) };
  return { methods, facts: [] };
}

function wordIndexFacts(input: unknown, output: unknown): Fact[] {
  const request = corpus.wordIndex.call.safeParse(input);
  const result = corpus.wordIndex.result.safeParse(output);
  const facts: Fact[] = [];
  if (request.success) facts.push(['Documents', String(request.data.program.documents.length)]);
  if (result.success) facts.push(['Distinct words', String(result.data.terms.length)]);
  return facts;
}

function languageFacts(input: unknown, output: unknown): Fact[] {
  if (language.tokenize.call.safeParse(input).success) {
    const result = language.tokenize.result.safeParse(output);
    return result.success ? [['Returned tokens', String(result.data.tokens.length)]] : [];
  }
  const request = language.parse.call.safeParse(input);
  if (!request.success) return [];
  const facts: Fact[] = [['Input tokens', request.data.program.tokens.join(' · ')]];
  const result = language.parse.result.safeParse(output);
  if (result.success) facts.push(['Complete readings', String(result.data.readings.length)]);
  return facts;
}

function graphObservation(input: unknown, output: unknown) {
  const request = frames.baseframe.call.safeParse(input);
  const facts: Fact[] = [];
  if (!request.success) return { facts };

  const { program } = request.data;
  const nodes = program.nodes[0].values.length;
  const links = program.links[0]?.values.length ?? 0;
  facts.push(['Graph', nodes + ' Nodes · ' + links + ' Links']);
  const result = frames.baseframe.result.safeParse(output);
  if (result.success) {
    const { table, bindings } = result.data;
    const paths = bindings.reduce((n, b) => n + (Array.isArray(b) ? b.length : 1), 0);
    facts.push(['Returned rows', String(table.rows.length)], ['Contributing paths', String(paths)]);
  }
  return { facts, gql: notation(program) };
}

function featureFacts(input: unknown, output: unknown): Fact[] {
  const request = frames.metaframe.call.safeParse(input);
  if (!request.success) return [];
  const { model, features, plan } = request.data.program;
  const selection = plan.select_where ? 'Keep ' + plan.select_where + ' → ' : '';
  const facts: Fact[] = [
    ['Model', model.id],
    ['Proposed', features.map(f => f.name).join(', ')],
    ['Plan', selection + plan.project.join(', ')],
  ];

  const result = frames.metaframe.result.safeParse(output);
  if (!result.success) return facts;
  const { admitted, refused, table } = result.data;
  facts.push(
    ['Admitted', admitted.join(', ') || 'None'],
    ['Refused', refused.map(r => r.feature + ' · ' + r.reason).join(', ') || 'None'],
    ['Returned rows', String(table.rows.length)],
  );
  return facts;
}
